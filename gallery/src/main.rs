//! Интерактивная галерея TNEngine.
mod samples;

use tnengine::{
    components::scroll::ScrollableElement,
    gpui::{self, FontWeight},
    prelude::*,
};

const LOCALES: [(&str, &str); 2] = [
    ("en", include_str!("../locales/en.ftl")),
    ("ru", include_str!("../locales/ru.ftl")),
];

fn main() -> gpui::Result<()> {
    let mut app = Application::new("TNEngine Gallery")
        .id("com.thenofis.tn-gallery")
        .version(env!("CARGO_PKG_VERSION"))
        .theme(Theme::new().accent(Accent::Teal).mode(ThemeMode::Dark))
        .size(1100., 760.)
        .min_size(690., 490.);
    for (lang, ftl) in LOCALES {
        app = app.locale(lang, ftl);
    }
    app.run(Gallery::new)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Controls,
    Fields,
    Feedback,
    Foundation,
    Layout,
    Settings,
}

impl Page {
    const ALL: [Self; 6] = [
        Self::Controls,
        Self::Fields,
        Self::Feedback,
        Self::Foundation,
        Self::Layout,
        Self::Settings,
    ];
    fn info(self) -> (IconName, &'static str, &'static str) {
        use IconName as I;
        match self {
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

struct Gallery {
    page: Page,
    search: Entity<InputState>,
    name: Entity<InputState>,
    feedback: ui::State,
    split: bool,
    archive: bool,
}

impl Gallery {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(w, cx).placeholder(tr(cx, "gallery-search")));
        let name = cx.new(|cx| InputState::new(w, cx).placeholder(tr(cx, "gallery-untitled")));
        cx.subscribe(&search, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify()
            }
        })
        .detach();
        cx.observe_global_in::<ui::Translations>(w, |this, w, cx| {
            for (input, key) in [
                (&this.search, "gallery-search"),
                (&this.name, "gallery-untitled"),
            ] {
                input.update(cx, |field, cx| field.set_placeholder(tr(cx, key), w, cx));
            }
        })
        .detach();
        Self {
            page: Page::Controls,
            search,
            name,
            feedback: ui::State::Empty,
            split: true,
            archive: false,
        }
    }

    fn nav(&self, compact: bool, cx: &mut Context<Self>) -> gpui::Div {
        let t = tokens(cx);
        let brand = ui::row(cx)
            .h(px(38.))
            .px_2()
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
        let mut sidebar = layout::sidebar(cx)
            .gap_1()
            .px(px(12.))
            .when(compact, |s| s.items_center())
            .child(brand)
            .child(div().h(t.padding));
        for page in Page::ALL {
            if page == Page::Settings {
                sidebar = sidebar
                    .child(div().flex_1())
                    .child(ui::divider(cx))
                    .child(div().h(t.gap));
            }
            let (icon, key, _) = page.info();
            let selected = self.page == page;
            let item = if compact {
                ui::icon_button(key, icon, tr(cx, key), cx)
                    .aria_selected(selected)
                    .when(selected, |s| {
                        s.bg(t.colors.selected).text_color(t.colors.accent)
                    })
            } else {
                layout::nav_item(key, icon, tr(cx, key), selected, cx)
            };
            sidebar = sidebar.child(item.on_click(cx.listener(move |this, _, _, cx| {
                this.page = page;
                cx.notify();
            })));
        }
        sidebar
    }

    fn body(&self, cx: &mut Context<Self>) -> gpui::Div {
        match self.page {
            Page::Controls => self.controls(cx),
            Page::Fields => self.fields(cx),
            Page::Feedback => self.feedback(cx),
            Page::Foundation => samples::foundation(cx),
            Page::Layout => self.layout_sample(cx),
            Page::Settings => settings::page(
                cx,
                ui::column(cx)
                    .child(ui::divider(cx))
                    .child(ui::heading(tr(cx, "gallery-custom"), cx))
                    .child(settings::switch_row(
                        "gallery.labels",
                        tr(cx, "gallery-show-labels"),
                        cx,
                    )),
            ),
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let compact = w.viewport_size().width < px(860.);
        let inset = if compact { px(20.) } else { px(36.) };
        let switch = if t.dark {
            IconName::Sun
        } else {
            IconName::Moon
        };
        let next = if t.dark { "tn-light" } else { "tn-dark" };
        let (_, key, desc) = self.page.info();
        let top = ui::row(cx)
            .justify_between()
            .px(inset)
            .h(px(66.))
            .flex_shrink_0()
            .border_b_1()
            .border_color(t.colors.border)
            .child(
                ui::row(cx)
                    .child(
                        div()
                            .text_color(t.colors.muted)
                            .child(tr(cx, "gallery-name")),
                    )
                    .child(
                        Icon::new(IconName::ChevronRight)
                            .small()
                            .text_color(t.colors.muted),
                    )
                    .child(div().font_weight(FontWeight::MEDIUM).child(tr(cx, key))),
            )
            .child(
                ui::icon_button("mode-toggle", switch, tr(cx, next), cx).on_click(
                    move |_, w, cx| {
                        update_preferences(w, cx, |p| {
                            p.theme.mode = if t.dark {
                                ThemeMode::Light
                            } else {
                                ThemeMode::Dark
                            }
                        })
                    },
                ),
            );
        let content = ui::column(cx)
            .px(inset)
            .py(px(26.))
            .gap(px(24.))
            .w_full()
            .flex_shrink_0()
            .child(
                ui::column(cx)
                    .gap_1()
                    .child(ui::title(tr(cx, key), cx))
                    .child(div().text_color(t.colors.muted).child(tr(cx, desc))),
            )
            .child(self.body(cx));
        let body = layout::page(cx).child(top).child(
            div()
                .id(("page", self.page as usize))
                .flex_1()
                .min_h_0()
                .child(content)
                .overflow_y_scrollbar(),
        );
        layout::split(
            if compact { px(76.) } else { px(224.) },
            self.nav(compact, cx),
            body,
            cx,
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn translations_cover_gallery_and_engine() {
        let catalog = tnengine::core::i18n::Catalog::new(&super::LOCALES).unwrap();
        for lang in catalog.languages() {
            assert_eq!(catalog.missing(lang), Vec::<&str>::new());
        }
    }
}
