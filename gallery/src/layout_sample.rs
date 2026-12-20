//! Сравнение одной и двух панелей в реальной области просмотра.
use super::{Gallery, Layout};
use tnengine::{
    components::{ActiveTheme, InteractiveElementExt, resize_handle},
    gpui::{Axis, ClickEvent, Div, DragMoveEvent, Empty, Pixels, Role},
    prelude::*,
};

pub(super) const INITIAL_WIDTH: Pixels = px(190.);
const STEP: Pixels = px(16.);

struct ResizeMenu;

struct Panes {
    menu: Pixels,
    workspace: Pixels,
    min: Pixels,
    max: Pixels,
    compact: bool,
}

impl Panes {
    fn new(width: Pixels, split: bool, requested: Pixels, t: ui::Tokens) -> Self {
        let inner = width - px(2.);
        let min = (t.body * 11.).max(px(164.));
        let max = (inner - t.body * 15.).min(px(320.));
        let compact = max <= min;
        let menu = if !split {
            px(0.)
        } else if compact {
            px(64.)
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
        ui::choice_group("panes", tr(cx, "gallery-layout"), buttons, cx)
            .when(layout.short_header, |s| s.w_full())
    }

    fn sample_menu(&self, panes: &Panes, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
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
            button.on_click(cx.listener(move |this, _, _, cx| {
                this.archive = archive;
                cx.notify();
            }))
        });
        let menu = ui::Toolbar::new("sample-menu")
            .axis(Axis::Vertical)
            .aria_label(tr(cx, "gallery-folders"))
            .flex()
            .flex_col()
            .gap(t.gap)
            .when(panes.compact, |s| s.items_center())
            .children(items);
        layout::sidebar(cx)
            .when(panes.compact, |s| s.px_2())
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

    fn split_view(&self, panes: &Panes, detail: Div, cx: &Context<Self>) -> Div {
        let menu = self.sample_menu(panes, cx);
        if panes.compact {
            return layout::split(panes.menu, menu, detail, cx);
        }
        let handle = resize_handle("sample-divider", Axis::Horizontal)
            .on_drag(ResizeMenu, |_, _, _, cx| cx.new(|_| Empty))
            .on_double_click(cx.listener(Self::reset_menu_width));
        let detail = detail.relative().child(handle);
        let (min, max) = (panes.min, panes.max);
        layout::split(panes.menu, menu.border_r_0(), detail, cx).on_drag_move(cx.listener(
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

    pub(super) fn layout_sample(&self, width: Pixels, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let panes = Panes::new(width, self.split, self.sidebar_width, t);
        let (icon, key) = if self.archive {
            (IconName::Archive, "gallery-archive")
        } else {
            (IconName::Inbox, "gallery-inbox")
        };
        let measure = ui::row(cx)
            .w_full()
            .child(ui::divider(cx).w_auto().flex_1())
            .child(
                ui::caption(format!("{:.0} px", panes.workspace.as_f32()), cx)
                    .id("workspace-width")
                    .role(Role::Label)
                    .aria_value(format!(
                        "{} · {:.0} px",
                        tr(cx, "gallery-detail"),
                        panes.workspace.as_f32()
                    ))
                    .font_family(cx.theme().mono_font_family.clone()),
            )
            .child(ui::divider(cx).w_auto().flex_1());
        let detail = ui::panel(cx)
            .size_full()
            .items_center()
            .child(div().flex_1())
            .child(Icon::new(icon).size(t.title).text_color(t.colors.accent))
            .child(ui::heading(tr(cx, key), cx))
            .child(ui::caption(tr(cx, "gallery-detail"), cx))
            .child(div().flex_1())
            .child(measure);
        let content = if self.split {
            self.split_view(&panes, detail, cx)
        } else {
            layout::page(cx).child(detail)
        };
        ui::column(cx)
            .child(
                div()
                    .h((t.body * 20.).clamp(px(240.), px(340.)))
                    .rounded(t.panel_radius)
                    .overflow_hidden()
                    .border_1()
                    .border_color(t.colors.border)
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
                        assert_eq!(panes.menu, px(64.));
                        assert!(panes.workspace >= px(216.));
                    } else {
                        assert!(panes.menu >= panes.min && panes.menu <= panes.max);
                        assert!(panes.workspace >= t.body * 15.);
                    }
                }
            }
        }
    }
}
