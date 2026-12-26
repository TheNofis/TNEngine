use super::{Gallery, Layout};
use crate::{appearance, playground::Example};
use tnengine::{
    components::WindowExt,
    gpui::{self, Anchor, AnyElement},
    prelude::*,
};

gpui::actions!(gallery, [FindSection, SwitchPane]);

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
        self.setting = None;
        // Поиск может открыть другой пример внутри уже прокрученного конструктора.
        self.scroll.set_offset(Default::default());
        cx.notify();
    }

    fn focus_content(&self, w: &mut Window, cx: &mut App) {
        match self.page {
            Page::Playground => self.playground.read(cx).selected_focus().focus(w, cx),
            Page::Feedback => self.feedback_focus[self.feedback as usize].focus(w, cx),
            Page::Layout => self.layout_focus[self.split as usize].focus(w, cx),
            _ => self.content_focus.focus(w, cx),
        }
    }

    pub(super) fn switch_pane(&self, w: &mut Window, cx: &mut Context<Self>) {
        if w.has_active_dialog(cx) {
            return;
        }
        if self.content_focus.contains_focused(w, cx) {
            self.section_focus[self.page as usize].focus(w, cx);
        } else {
            self.scroll.set_offset(Default::default());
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

    pub(super) fn dock(&self, layout: Layout, cx: &mut Context<Self>) -> ui::Toolbar {
        let t = tokens(cx);
        let items = Page::ALL.map(|page| {
            let (icon, key, _) = page.info();
            layout::nav_icon(key, icon, tr(cx, key), self.page == page, cx)
                .track_focus(&self.section_focus[page as usize])
                .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)))
        });
        let dock = layout::dock("sections", tr(cx, "gallery-sections"), items, cx);
        if !layout.wide {
            return dock;
        }
        dock.child(
            div()
                .mx_1()
                .h(t.control * 0.6)
                .w(px(1.))
                .bg(t.colors.border),
        )
        .children(self.actions(Anchor::BottomRight, cx))
    }

    /// Поиск, палитра и яркость. В широком окне стоят в доке, в узком в шапке.
    pub(super) fn actions(&self, anchor: Anchor, cx: &mut Context<Self>) -> [AnyElement; 3] {
        let (switch, next, mode) = if tokens(cx).dark {
            (IconName::Sun, "tn-light", ThemeMode::Light)
        } else {
            (IconName::Moon, "tn-dark", ThemeMode::Dark)
        };
        let search = ui::icon_button("quick-search", IconName::Search, tr(cx, "gallery-find"), cx)
            .on_click(cx.listener(|this, _, w, cx| this.find_section(w, cx)));
        let mode = ui::icon_button("mode-toggle", switch, tr(cx, next), cx)
            .on_click(move |_, w, cx| update_preferences(w, cx, |p| p.theme.mode = mode));
        [
            search.into_any_element(),
            appearance::picker(anchor, cx).into_any_element(),
            mode.into_any_element(),
        ]
    }
}
