//! Сравнение одной и двух панелей в реальной области просмотра.
use super::{Gallery, Layout};
use std::rc::Rc;
use tnengine::{
    components::{ActiveTheme, InteractiveElementExt, resize_handle},
    gpui::{AnyElement, Axis, ClickEvent, Div, DragMoveEvent, Empty, FontWeight, Pixels, Role},
    prelude::*,
};

pub(super) const INITIAL_WIDTH: Pixels = px(190.);
const STEP: Pixels = px(16.);

/// Тестовые письма: значок, заголовок и пояснение.
pub(super) const LETTERS: [(IconName, &str, &str); 4] = [
    (
        IconName::Palette,
        "gallery-letter-mockup",
        "gallery-letter-mockup-text",
    ),
    (
        IconName::FileText,
        "gallery-letter-report",
        "gallery-letter-report-text",
    ),
    (
        IconName::Calendar,
        "gallery-letter-meeting",
        "gallery-letter-meeting-text",
    ),
    (
        IconName::Package,
        "gallery-letter-release",
        "gallery-letter-release-text",
    ),
];

struct ResizeMenu;

struct Panes {
    menu: Pixels,
    workspace: Pixels,
    min: Pixels,
    max: Pixels,
    compact: bool,
}

impl Panes {
    /// Ширина меню из одних значков вместе с отступами вокруг панели.
    fn icons(t: ui::Tokens) -> Pixels {
        t.control.max(px(38.)) + t.gap * 3. + px(8.)
    }

    fn new(width: Pixels, split: bool, requested: Pixels, t: ui::Tokens) -> Self {
        let inner = width;
        let min = (t.body * 11.).max(px(164.));
        // Письму рядом с меню нужно место под заголовок, иначе остаются значки.
        let max = (inner - t.body * 19.).min(px(320.));
        let compact = max <= min;
        let menu = if !split {
            px(0.)
        } else if compact {
            Self::icons(t)
        } else {
            requested.clamp(min, max)
        };
        Self {
            menu,
            workspace: inner - menu,
            min,
            max,
            compact,
        }
    }
}

impl Gallery {
    pub(super) fn layout_picker(&self, layout: Layout, cx: &Context<Self>) -> ui::Toolbar {
        let buttons = [
            (false, "gallery-one", IconName::RectangleHorizontal),
            (true, "gallery-two", IconName::PanelLeft),
        ]
        .map(|(two, key, icon)| {
            ui::button(key, tr(cx, key), cx)
                .selected(self.split == two)
                .track_focus(&self.layout_focus[two as usize])
                .when(layout.short_header, |s| s.px(px(4.)).flex_grow(1.))
                .when(!layout.short_header, |s| s.icon(icon))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.split = two;
                    cx.notify();
                }))
        });
        ui::raise(
            ui::choice_group("panes", tr(cx, "gallery-layout"), buttons, cx),
            cx,
        )
        .when(layout.short_header, |s| s.w_full())
    }

    fn sample_menu(&self, panes: &Panes, w: &mut Window, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let glide = ui::Glide::new("folder-marker", w, cx);
        let items = [
            (false, "gallery-inbox", IconName::Inbox),
            (true, "gallery-archive", IconName::Archive),
        ]
        .map(|(archive, key, icon)| {
            let selected = self.archive == archive;
            let button = if panes.compact {
                layout::nav_icon(key, icon, tr(cx, key), selected, cx)
            } else {
                layout::nav_item(key, icon, tr(cx, key), selected, cx)
            };
            let button = button.on_click(cx.listener(move |this, _, _, cx| {
                this.archive = archive;
                cx.notify();
            }));
            glide.track(usize::from(archive), button)
        });
        let menu = ui::Toolbar::new("sample-menu")
            .axis(Axis::Vertical)
            .aria_label(tr(cx, "gallery-folders"))
            .flex()
            .flex_col()
            .gap(t.gap)
            .child(glide.layer())
            .children(items);
        layout::sidebar(cx)
            .when(panes.compact, |s| s.px(px(4.)))
            .child(menu)
    }

    fn reset_menu_width(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_width = INITIAL_WIDTH;
        cx.notify();
    }

    fn menu_width(&self, panes: Panes, cx: &Context<Self>) -> Div {
        let label = tr(cx, "gallery-menu-width");
        let value = panes.menu;
        let step = |increase| {
            let (icon, key, next) = if increase {
                (
                    IconName::Plus,
                    "gallery-increase",
                    (value + STEP).min(panes.max),
                )
            } else {
                (
                    IconName::Minus,
                    "gallery-decrease",
                    (value - STEP).max(panes.min),
                )
            };
            ui::icon_button(
                ("menu-width", usize::from(increase)),
                icon,
                format!("{label} · {}", tr(cx, key)),
                cx,
            )
            .disabled(next == value)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.sidebar_width = next;
                cx.notify();
            }))
        };
        let buttons = ui::row(cx)
            .child(step(false))
            .child(
                div()
                    .text_center()
                    .font_family(cx.theme().mono_font_family.clone())
                    .w(tokens(cx).body * 4.5)
                    .child(format!("{:.0} px", value.as_f32()))
                    .when(!cx.has_active_drag(), |s| {
                        s.child(ui::announcement(
                            "menu-measure",
                            format!("{label} · {:.0} px", value.as_f32()),
                        ))
                    }),
            )
            .child(step(true))
            .child(
                ui::icon_button(
                    "reset-menu-width",
                    IconName::RotateCcw,
                    tr(cx, "gallery-reset-menu"),
                    cx,
                )
                .disabled(self.sidebar_width == INITIAL_WIDTH)
                .on_click(cx.listener(Self::reset_menu_width)),
            );
        ui::column(cx)
            .gap_0()
            .child(ui::setting_row(label, buttons, cx).pb_0())
            .child(ui::caption(tr(cx, "gallery-drag-menu"), cx))
    }

    fn split_view(
        &self,
        panes: &Panes,
        detail: Div,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let menu = self.sample_menu(panes, w, cx);
        if panes.compact {
            return layout::split(panes.menu, menu, detail, cx);
        }
        // Захват стоит в просвете между панелями и подсвечивается под указателем.
        let c = tokens(cx).colors;
        let shift = layout::margin(cx) / -2.;
        let handle = resize_handle("sample-divider", Axis::Horizontal)
            .with_appearance(Rc::new(move |handle, _, _| {
                let active = handle.is_active();
                Some(
                    div()
                        .relative()
                        .left(shift)
                        .flex_none()
                        .h_full()
                        .w(px(1.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .flex_none()
                                .w(px(4.))
                                .h(px(40.))
                                .rounded_full()
                                .bg(if active {
                                    c.fill
                                } else {
                                    c.muted.opacity(0.35)
                                })
                                .group_hover("handle", |s| s.bg(c.fill)),
                        )
                        .into_any_element(),
                )
            }))
            .on_drag(ResizeMenu, |_, _, _, cx| cx.new(|_| Empty))
            .on_double_click(cx.listener(Self::reset_menu_width));
        let detail = detail.relative().child(handle);
        let (min, max) = (panes.min, panes.max);
        layout::split(panes.menu, menu, detail, cx).on_drag_move(cx.listener(
            move |this, e: &DragMoveEvent<ResizeMenu>, _, cx| {
                let width = (e.event.position.x - e.bounds.left())
                    .round()
                    .clamp(min, max);
                if this.sidebar_width != width {
                    this.sidebar_width = width;
                    cx.notify();
                }
            },
        ))
    }

    /// Письма открытой папки. Кнопка строки переносит письмо в другую папку.
    fn letters(&self, cx: &Context<Self>) -> AnyElement {
        let t = tokens(cx);
        let (icon, action) = if self.archive {
            (IconName::Inbox, "gallery-to-inbox")
        } else {
            (IconName::Archive, "gallery-to-archive")
        };
        let mut rows = LETTERS
            .into_iter()
            .enumerate()
            .filter(|(i, _)| self.archived[*i] == self.archive)
            .map(|(i, (mark, title, text))| {
                let title = tr(cx, title);
                ui::row(cx)
                    .flex_shrink_0()
                    .gap(t.padding * 0.6)
                    .p(t.gap * 0.75)
                    .rounded(t.radius)
                    .hover(|s| s.bg(t.colors.control))
                    .child(
                        ui::badge(Icon::new(mark).size(t.body), t.colors.accent, cx)
                            .size(t.control),
                    )
                    .child(
                        ui::column(cx)
                            .gap_0()
                            .min_w_0()
                            .flex_1()
                            .child(
                                div()
                                    .font_weight(FontWeight::MEDIUM)
                                    .truncate()
                                    .child(title.clone()),
                            )
                            .child(ui::caption(tr(cx, text), cx).truncate()),
                    )
                    .child(
                        ui::icon_button(
                            ("move-letter", i),
                            icon,
                            format!("{} · {title}", tr(cx, action)),
                            cx,
                        )
                        .on_click(cx.listener(move |this, _, w, cx| {
                            this.archived[i] = !this.archived[i];
                            // Строка с кнопкой исчезнет, фокус остаётся в разделе.
                            this.layout_focus[this.split as usize].focus(w, cx);
                            cx.notify();
                        })),
                    )
            })
            .peekable();
        let list = div()
            .id("letters")
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .w_full()
            .overflow_y_scroll();
        if rows.peek().is_none() {
            return list
                .justify_center()
                .child(ui::state_view(ui::State::Empty, tr(cx, "gallery-folder-empty"), cx).p_0())
                .into_any_element();
        }
        list.children(rows).into_any_element()
    }

    pub(super) fn layout_sample(
        &self,
        width: Pixels,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = tokens(cx);
        let panes = Panes::new(width, self.split, self.sidebar_width, t);
        let margin = layout::margin(cx);
        let workspace = panes.workspace + if self.split { margin } else { px(0.) };
        let measure = ui::row(cx)
            .w_full()
            .child(ui::divider(cx).w_auto().flex_1())
            .child(
                ui::caption(format!("{:.0} px", workspace.as_f32()), cx)
                    .id("workspace-width")
                    .role(Role::Label)
                    .aria_value(format!(
                        "{} · {:.0} px",
                        tr(cx, "gallery-detail"),
                        workspace.as_f32()
                    ))
                    .font_family(cx.theme().mono_font_family.clone()),
            )
            .child(ui::divider(cx).w_auto().flex_1());
        let detail = ui::card(cx)
            .size_full()
            .p(t.padding * 0.75)
            .child(self.letters(cx))
            .child(measure);
        let detail = div()
            .size_full()
            .py(margin)
            .pr(margin)
            .when(!self.split, |s| s.pl(margin))
            .child(detail);
        let content = if self.split {
            self.split_view(&panes, detail, w, cx)
        } else {
            layout::page(cx).child(detail)
        };
        ui::column(cx)
            .child(
                div()
                    .h((t.body * 24.).clamp(px(280.), px(400.)))
                    // Панели выравниваются по краю страницы, отступы уходят наружу.
                    .m(-margin)
                    .child(content),
            )
            .when(self.split, |s| {
                if panes.compact {
                    s.child(ui::caption(tr(cx, "gallery-menu-compact"), cx))
                } else {
                    s.child(self.menu_width(panes, cx))
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sidebar_does_not_displace_the_workspace() {
        for font_size in 12..=20 {
            let t = ui::Tokens::resolve(
                Theme {
                    font_size,
                    ..Theme::default()
                },
                true,
            );
            for width in 375..=1920 {
                let content = Layout::new(px(width as f32), t).content;
                let single = Panes::new(content, false, INITIAL_WIDTH, t);
                assert_eq!(single.menu, px(0.));
                for choice in [px(0.), INITIAL_WIDTH, px(480.)] {
                    let panes = Panes::new(content, true, choice, t);
                    assert_eq!(single.workspace, panes.menu + panes.workspace);
                    if panes.compact {
                        assert_eq!(panes.menu, Panes::icons(t));
                        assert!(panes.workspace >= px(216.));
                    } else {
                        assert!(panes.menu >= panes.min && panes.menu <= panes.max);
                        assert!(panes.workspace >= t.body * 19.);
                    }
                }
            }
        }
    }
}
