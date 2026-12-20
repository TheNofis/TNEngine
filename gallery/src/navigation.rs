use super::{Gallery, Layout};
use crate::{appearance, playground::Example};
use std::cell::Cell;
use tnengine::{
    components::{
        WindowExt,
        button::Button,
        command::{Command, CommandGroup, CommandItem, CommandState},
        kbd::Kbd,
        scroll::ScrollableElement,
    },
    gpui::{self, Div, FontWeight, Pixels},
    prelude::*,
};

gpui::actions!(gallery, [FindSection, SwitchPane]);

struct MenuSpacing {
    row: Pixels,
    gap: Pixels,
    bottom: Pixels,
    headings: bool,
}

impl MenuSpacing {
    const FOCUS: Pixels = px(4.);
    const DIVIDER_GAP: Pixels = px(8.);

    fn new(layout: Layout, height: Pixels, t: ui::Tokens) -> Self {
        let rows = Page::ALL.len() as f32;
        let normal = if layout.compact {
            t.control.max(px(38.))
        } else {
            t.control + t.gap
        };
        // Свободное место после шапки, рамок фокуса и разделителя настроек.
        let space = height - layout.header_height - Self::FOCUS * 2. - Self::DIVIDER_GAP - px(1.);
        let headings = !layout.compact
            && space >= (normal + px(4.)) * rows + px(12.) + (t.body * 2. + px(28.)) * 2.;
        let tight = space < (normal + px(4.)) * rows + px(12.);
        let (gap, bottom) = if tight {
            (px(3.), px(6.))
        } else {
            (px(4.), px(12.))
        };
        let row = ((space - bottom) / rows - gap)
            .floor()
            .clamp(px(32.), normal);
        Self {
            row,
            gap,
            bottom,
            headings,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Page {
    Playground,
    Controls,
    Fields,
    Feedback,
    Foundation,
    Layout,
    Settings,
}

impl Page {
    pub(super) const ALL: [Self; 7] = [
        Self::Playground,
        Self::Controls,
        Self::Fields,
        Self::Feedback,
        Self::Foundation,
        Self::Layout,
        Self::Settings,
    ];

    pub(super) fn info(self) -> (IconName, &'static str, &'static str) {
        use IconName as I;
        match self {
            Self::Playground => (
                I::SlidersHorizontal,
                "gallery-playground",
                "gallery-playground-desc",
            ),
            Self::Controls => (
                I::MousePointerClick,
                "gallery-controls",
                "gallery-controls-desc",
            ),
            Self::Fields => (I::TextCursorInput, "gallery-fields", "gallery-fields-desc"),
            Self::Feedback => (I::Bell, "gallery-feedback", "gallery-feedback-desc"),
            Self::Foundation => (
                I::SwatchBook,
                "gallery-foundation",
                "gallery-foundation-desc",
            ),
            Self::Layout => (I::Columns2, "gallery-layout", "gallery-layout-desc"),
            Self::Settings => (I::Settings, "tn-settings", "tn-settings-hint"),
        }
    }
}

impl Gallery {
    pub(super) fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        // Поиск может открыть другой пример внутри уже прокрученного конструктора.
        self.scroll.set_offset(Default::default());
        cx.notify();
    }

    fn focus_content(&self, w: &mut Window, cx: &mut App) {
        if self.page == Page::Playground {
            self.playground.read(cx).selected_focus().focus(w, cx);
        } else {
            self.content_focus.focus(w, cx);
        }
    }

    pub(super) fn switch_pane(&self, w: &mut Window, cx: &mut Context<Self>) {
        if w.has_active_dialog(cx) {
            return;
        }
        if self.content_focus.contains_focused(w, cx) {
            self.current_section.focus(w, cx);
            w.focus_next(cx);
        } else {
            self.focus_content(w, cx);
        }
    }

    pub(super) fn open_page(&mut self, page: Page, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(page, cx);
        self.focus_content(w, cx);
    }

    pub(super) fn open_example(
        &mut self,
        example: Example,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.navigate(Page::Playground, cx);
        self.playground.update(cx, |pg, cx| pg.select(example, cx));
        self.focus_content(w, cx);
    }

    pub(super) fn find_section(&self, w: &mut Window, cx: &mut Context<Self>) {
        if w.has_active_dialog(cx) {
            return;
        }
        let state = cx.new(|cx| CommandState::new(w, cx));
        let initial_focus = Cell::new(true);
        let view = cx.weak_entity();
        let current = self.page;
        let selected = self.playground.read(cx).example();
        w.open_dialog(cx, move |dialog, w, cx| {
            let viewport = w.viewport_size();
            if initial_focus.replace(false) {
                state.update(cx, |cmd, cx| cmd.focus(w, cx));
            }
            let pages = Page::ALL.map(|page| {
                let (icon, key, _) = page.info();
                CommandItem::new()
                    .label(tr(cx, key))
                    .icon(icon)
                    .checked(page == current)
            });
            let examples = Example::ALL.map(|example| {
                let (icon, key) = example.info();
                let name = tr(cx, key);
                CommandItem::new()
                    .keywords([format!("{} · {name}", tr(cx, "gallery-playground"))])
                    .label(name)
                    .icon(icon)
                    .checked(current == Page::Playground && selected == example)
            });
            let view = view.clone();
            let command = Command::new(&state)
                .bordered(false)
                .placeholder(tr(cx, "gallery-find"))
                .aria_label(tr(cx, "gallery-find"))
                .highlight_matches(true)
                .max_h((viewport.height - px(180.)).clamp(px(120.), px(430.)))
                .group(
                    CommandGroup::new()
                        .label(tr(cx, "gallery-sections"))
                        .items(pages),
                )
                .group(
                    CommandGroup::new()
                        .label(tr(cx, "gallery-samples"))
                        .items(examples),
                )
                .empty(|_, _, cx| {
                    ui::state_view(ui::State::Empty, tr(cx, "gallery-search-help"), cx)
                })
                .on_confirm(move |index, w, cx| {
                    w.close_dialog(cx);
                    let _ = view.update(cx, |this, cx| {
                        if index.section == 0
                            && let Some(&page) = Page::ALL.get(index.row)
                        {
                            this.open_page(page, w, cx);
                        } else if index.section == 1
                            && let Some(&example) = Example::ALL.get(index.row)
                        {
                            this.open_example(example, w, cx);
                        }
                    });
                });
            dialog
                .width((viewport.width - px(32.)).min(px(500.)))
                .close_button(false)
                .p_0()
                .child(command)
        });
    }

    pub(super) fn nav(&self, layout: Layout, height: Pixels, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let compact = layout.compact;
        let inset = px(if compact { 6. } else { 12. });
        let spacing = MenuSpacing::new(layout, height, t);
        let brand = ui::row(cx)
            .h(layout.header_height)
            .flex_shrink_0()
            .when(!compact, |s| s.pl(inset + px(8.)).pr(inset))
            .when(compact, |s| s.justify_center())
            .child(
                Icon::new(IconName::Component)
                    .text_color(t.colors.accent)
                    .size(if compact { px(25.) } else { px(30.) }),
            )
            .when(!compact, |s| {
                s.child(
                    ui::column(cx)
                        .min_w_0()
                        .gap_0()
                        .child(ui::heading("TNEngine", cx))
                        .child(
                            ui::caption(
                                tr(
                                    cx,
                                    if t.body <= px(15.) {
                                        "gallery-name"
                                    } else {
                                        "gallery-custom"
                                    },
                                ),
                                cx,
                            )
                            .truncate(),
                        ),
                )
            });
        // Отступ внутри прокрутки оставляет место для внешней рамки фокуса.
        let mut menu = ui::column(cx)
            .px(inset)
            .py(MenuSpacing::FOCUS)
            .gap(spacing.gap)
            .when(compact, |s| s.items_center());
        let sidebar = layout::sidebar(cx)
            .gap(spacing.gap)
            .p_0()
            .pb(spacing.bottom)
            .child(brand);
        let mut sections = ui::Toolbar::new("sidebar-sections")
            .axis(gpui::Axis::Vertical)
            .aria_label(tr(cx, "gallery-sections"))
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .gap(spacing.gap);
        for page in Page::ALL {
            if spacing.headings && matches!(page, Page::Controls | Page::Foundation) {
                let section = if page == Page::Controls {
                    "gallery-library"
                } else {
                    "gallery-system"
                };
                menu = menu.child(
                    ui::caption(tr(cx, section), cx)
                        .font_weight(FontWeight::MEDIUM)
                        .px(px(12.))
                        .pt(px(20.))
                        .pb_1(),
                );
            }
            let (icon, key, _) = page.info();
            let selected = self.page == page;
            let item = if compact {
                ui::icon_button(key, icon, tr(cx, key), cx)
                    .size(t.control.max(px(38.)))
                    .selected(selected)
                    .aria_selected(selected)
                    .when(selected, |s| {
                        s.bg(t.colors.selected).text_color(t.colors.accent)
                    })
            } else {
                layout::nav_item(key, icon, tr(cx, key), selected, cx)
            };
            let item = item.h(spacing.row).when(selected, |s| {
                s.tooltip(format!(
                    "{} · {} (F6)",
                    tr(cx, key),
                    tr(cx, "gallery-switch-pane")
                ))
            });
            let item = ui::row(cx)
                .w_full()
                .relative()
                .justify_center()
                .flex_shrink_0()
                .child(item.on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx))))
                .when(selected, |s| {
                    s.track_focus(&self.current_section).tab_stop(false).child(
                        div()
                            .absolute()
                            .left_0()
                            .h(t.body + px(4.))
                            .w(px(3.))
                            .rounded_full()
                            .bg(t.colors.accent),
                    )
                });
            if page == Page::Settings {
                sections = sections
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(menu)
                            .overflow_y_scrollbar()
                            .id("navigation"),
                    )
                    .child(
                        ui::column(cx)
                            .flex_shrink_0()
                            .px(inset)
                            .gap(MenuSpacing::DIVIDER_GAP)
                            .child(ui::divider(cx))
                            .child(item),
                    );
                break;
            }
            menu = menu.child(item);
        }
        sidebar.child(sections)
    }

    pub(super) fn toolbar(&self, layout: Layout, w: &Window, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let wide = !layout.short_header;
        let label = tr(cx, "gallery-find");
        let search = if wide {
            Button::new("quick-search")
                .ghost()
                .h(t.control + px(2.))
                .w((layout.content * 0.52).min(t.body * 26.).max(t.body * 21.))
                .px_3()
                .tab_stop(true)
                .border_1()
                .border_color(t.colors.border)
                .bg(t.colors.surface)
                .accessibility_label(label.clone())
                .child(
                    ui::row(cx)
                        .w_full()
                        .text_color(t.colors.muted)
                        .child(Icon::new(IconName::Search).size(t.body + px(2.)))
                        .child(div().flex_1().min_w_0().truncate().child(label))
                        .when_some(
                            Kbd::binding_for_action(&FindSection, Some("Gallery"), w),
                            |s, key| s.child(key.outline()),
                        ),
                )
        } else {
            ui::icon_button("quick-search", IconName::Search, label, cx)
        }
        .on_click(cx.listener(|this, _, w, cx| this.find_section(w, cx)));
        let (switch, next, mode) = if t.dark {
            (IconName::Sun, "tn-light", ThemeMode::Light)
        } else {
            (IconName::Moon, "tn-dark", ThemeMode::Dark)
        };
        let mut actions = ui::row(cx).when(!wide, |s| s.gap_1()).flex_shrink_0();
        let toolbar = ui::row(cx)
            .justify_between()
            .px(layout.inset)
            .h(layout.header_height)
            .flex_shrink_0()
            .border_b_1()
            .border_color(t.colors.border);
        let toolbar = if wide {
            toolbar.child(search)
        } else {
            actions = actions.child(search);
            toolbar.child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(tr(cx, self.page.info().1)),
            )
        };
        toolbar.child(
            actions
                .child(appearance::picker(wide, cx))
                .when(wide, |s| {
                    s.child(div().h(t.body + px(4.)).w(px(1.)).bg(t.colors.border))
                })
                .child(
                    ui::icon_button("mode-toggle", switch, tr(cx, next), cx).on_click(
                        move |_, w, cx| update_preferences(w, cx, |p| p.theme.mode = mode),
                    ),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_is_visible_at_minimum_height() {
        for density in [Density::Compact, Density::Normal, Density::Comfortable] {
            for font_size in 12..=20 {
                let t = ui::Tokens::resolve(
                    Theme {
                        density,
                        font_size,
                        ..Theme::default()
                    },
                    true,
                );
                for width in [375., 840., 1100.] {
                    let layout = Layout::new(px(width), t);
                    let menu = MenuSpacing::new(layout, px(360.), t);
                    assert!(!menu.headings);
                    assert!(menu.row >= px(33.));
                    let total = layout.header_height
                        + (menu.row + menu.gap) * Page::ALL.len() as f32
                        + MenuSpacing::FOCUS * 2.
                        + MenuSpacing::DIVIDER_GAP
                        + px(1.)
                        + menu.bottom;
                    assert!(total <= px(360.));
                }
            }
        }
    }
}
