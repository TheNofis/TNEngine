use super::{Gallery, Layout};
use crate::playground::Example;
use std::cell::Cell;
use tnengine::{
    components::{
        WindowExt,
        button::Button,
        command::{Command, CommandItem, CommandState},
        kbd::Kbd,
        popover::Popover,
        scroll::ScrollableElement,
    },
    gpui::{self, Anchor, Div, FontWeight, Pixels},
    prelude::*,
};

gpui::actions!(gallery, [FindSection]);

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

    pub(super) fn find_section(&self, w: &mut Window, cx: &mut Context<Self>) {
        if w.has_active_dialog(cx) {
            return;
        }
        let state = cx.new(|cx| CommandState::new(w, cx));
        let initial_focus = Cell::new(true);
        let view = cx.weak_entity();
        let current = self.page;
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
                CommandItem::new()
                    .label(format!(
                        "{} · {}",
                        tr(cx, "gallery-playground"),
                        tr(cx, key)
                    ))
                    .icon(icon)
            });
            let view = view.clone();
            let command = Command::new(&state)
                .bordered(false)
                .placeholder(tr(cx, "gallery-search"))
                .aria_label(tr(cx, "gallery-search"))
                .max_h((viewport.height - px(180.)).clamp(px(120.), px(370.)))
                .items(pages.into_iter().chain(examples))
                .empty(|_, _, cx| {
                    ui::state_view(ui::State::Empty, tr(cx, "gallery-search-help"), cx)
                })
                .on_confirm(move |index, w, cx| {
                    w.close_dialog(cx);
                    let _ = view.update(cx, |this, cx| {
                        if let Some(page) = Page::ALL.get(index.row) {
                            this.navigate(*page, cx);
                        } else if let Some(example) = Example::ALL.get(index.row - Page::ALL.len())
                        {
                            this.navigate(Page::Playground, cx);
                            this.playground.update(cx, |pg, cx| pg.select(*example, cx));
                        }
                        this.focus.focus(w, cx);
                    });
                });
            dialog
                .width((viewport.width - px(32.)).min(px(480.)))
                .close_button(false)
                .p_0()
                .child(command)
        });
    }

    pub(super) fn nav(&self, layout: Layout, height: Pixels, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let compact = layout.compact;
        let short = height < (t.control + t.gap) * 7. + px(208.);
        let brand = ui::row(cx)
            .h(t.control + px(18.))
            .flex_shrink_0()
            .px_2()
            .when(compact, |s| s.justify_center())
            .child(
                Icon::new(IconName::Component)
                    .text_color(t.colors.accent)
                    .size(px(26.)),
            )
            .when(!compact, |s| {
                s.child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(t.heading)
                        .child("TNEngine"),
                )
            });
        let mut menu = ui::column(cx)
            .gap(px(4.))
            .when(compact, |s| s.items_center());
        let mut sidebar = layout::sidebar(cx)
            .gap_2()
            .px(px(if compact { 6. } else { 12. }))
            .py(px(if short { 6. } else { 12. }))
            .child(brand);
        for page in Page::ALL {
            if !compact && !short && matches!(page, Page::Controls | Page::Foundation) {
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
            let item = item.on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)));
            if page == Page::Settings {
                sidebar = sidebar
                    .child(
                        div()
                            .flex_1()
                            .min_h_0()
                            .child(menu)
                            .overflow_y_scrollbar()
                            .id("navigation"),
                    )
                    .child(ui::divider(cx))
                    .child(ui::row(cx).justify_center().flex_shrink_0().child(item));
                break;
            }
            menu = menu.child(item);
        }
        sidebar
    }

    pub(super) fn toolbar(&self, layout: Layout, w: &Window, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let wide = !layout.short_header;
        let label = tr(cx, "gallery-search");
        let search = if wide {
            Button::new("quick-search")
                .ghost()
                .h(t.control)
                .px_3()
                .tab_stop(true)
                .border_1()
                .border_color(t.colors.border)
                .bg(t.colors.surface)
                .accessibility_label(label.clone())
                .child(
                    ui::row(cx)
                        .text_color(t.colors.muted)
                        .child(Icon::new(IconName::Search).size(t.body))
                        .child(div().pr(t.padding).child(label))
                        .when_some(
                            Kbd::binding_for_action(&FindSection, Some("Gallery"), w),
                            |s, key| s.child(key.outline()),
                        ),
                )
        } else {
            ui::icon_button("quick-search", IconName::Search, label, cx)
        };
        let (switch, next, mode) = if t.dark {
            (IconName::Sun, "tn-light", ThemeMode::Light)
        } else {
            (IconName::Moon, "tn-dark", ThemeMode::Dark)
        };
        let accent = Popover::new("pick-accent")
            .anchor(Anchor::TopRight)
            .trigger(
                ui::icon_button("accent-menu", IconName::Palette, tr(cx, "tn-accent"), cx)
                    .text_color(t.colors.accent),
            )
            .content(|_, _, cx| {
                let t = tokens(cx);
                settings::accent_picker(cx)
                    .w(t.control * 6. + t.gap * 5.)
                    .py_0()
            });
        let actions = ui::row(cx)
            .when(!wide, |s| s.gap_1())
            .flex_shrink_0()
            .child(search.on_click(cx.listener(|this, _, w, cx| this.find_section(w, cx))))
            .child(accent)
            .child(
                ui::icon_button("mode-toggle", switch, tr(cx, next), cx)
                    .on_click(move |_, w, cx| update_preferences(w, cx, |p| p.theme.mode = mode)),
            );
        let name = if layout.short_header && self.page == Page::Playground {
            tr(cx, "gallery-playground")
        } else if layout.content < t.body * 23. {
            "TNEngine".into()
        } else {
            tr(cx, "gallery-name")
        };
        ui::row(cx)
            .justify_between()
            .px(layout.inset)
            .h(t.control + px(if wide { 26. } else { 16. }))
            .flex_shrink_0()
            .border_b_1()
            .border_color(t.colors.border)
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .font_weight(FontWeight::MEDIUM)
                    .child(name),
            )
            .child(actions)
    }
}
