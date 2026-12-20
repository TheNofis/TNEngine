//! Интерактивная галерея TNEngine.
mod navigation;
mod playground;
mod samples;

use navigation::{FindSection, Page};
use playground::Playground;
use tnengine::{
    components::scroll::ScrollableElement,
    gpui::{self, FocusHandle, KeyBinding, Pixels},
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
        .min_size(375., 360.);
    for (lang, ftl) in LOCALES {
        app = app.locale(lang, ftl);
    }
    app.run(Gallery::new)
}

/// Все пороги примеров привязаны к оставшемуся после навигации месту.
#[derive(Clone, Copy)]
struct Layout {
    compact: bool,
    rail: Pixels,
    inset: Pixels,
    content: Pixels,
}

impl Layout {
    const MAX_WIDTH: Pixels = px(1120.);

    fn new(width: Pixels, t: ui::Tokens) -> Self {
        let compact = width < px(860.).max(t.body * 53.);
        let rail = if compact {
            (t.control + px(18.)).max(px(60.))
        } else {
            (t.body * 13.).max(px(220.))
        };
        let inset = if width < px(540.) {
            px(12.)
        } else if compact {
            px(20.)
        } else {
            ((width - rail) / 26.).clamp(px(24.), px(44.))
        };
        let content = (width - rail - inset * 2.).clamp(px(0.), Self::MAX_WIDTH);
        Self {
            compact,
            rail,
            inset,
            content,
        }
    }
}

struct Gallery {
    focus: FocusHandle,
    page: Page,
    playground: Entity<Playground>,
    search: Entity<InputState>,
    name: Entity<InputState>,
    feedback: ui::State,
    split: bool,
    archive: bool,
}

impl Gallery {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(w, cx);
        let shortcut = if cfg!(target_os = "macos") {
            "cmd-k"
        } else {
            "ctrl-k"
        };
        cx.bind_keys([KeyBinding::new(shortcut, FindSection, Some("Gallery"))]);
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
            focus,
            page: Page::Playground,
            playground: cx.new(|cx| Playground::new(w, cx)),
            search,
            name,
            feedback: ui::State::Empty,
            split: true,
            archive: false,
        }
    }

    fn body(&self, layout: Layout, cx: &mut Context<Self>) -> gpui::Div {
        let t = tokens(cx);
        let mut content = ui::column(cx)
            .w_full()
            .min_w_0()
            .max_w(Layout::MAX_WIDTH)
            .gap(t.padding + t.gap)
            .flex_shrink_0();
        if self.page != Page::Playground {
            let (_, key, desc) = self.page.info();
            content = content.child(
                ui::column(cx)
                    .gap_1()
                    .child(ui::title(tr(cx, key), cx))
                    .child(div().text_color(t.colors.muted).child(tr(cx, desc))),
            );
        }
        match self.page {
            Page::Playground => content.child(self.playground.clone()),
            Page::Controls => content.child(self.controls(cx)),
            Page::Fields => content.child(self.fields(cx)),
            Page::Feedback => content.child(self.feedback(cx)),
            Page::Foundation => content.child(samples::foundation(layout.content, cx)),
            Page::Layout => content.child(self.layout_sample(layout.content, cx)),
            Page::Settings => content.child(settings::page(
                cx,
                ui::column(cx)
                    .child(ui::divider(cx))
                    .child(ui::heading(tr(cx, "gallery-custom"), cx))
                    .child(settings::switch_row(
                        "gallery.labels",
                        tr(cx, "gallery-show-labels"),
                        cx,
                    )),
            )),
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let viewport = w.viewport_size();
        let layout = Layout::new(viewport.width, t);
        let content = ui::column(cx)
            .items_center()
            .px(layout.inset)
            .py(layout.inset.min(px(24.)))
            .w_full()
            .flex_shrink_0()
            .child(self.body(layout, cx));
        let body = layout::page(cx).child(self.toolbar(layout, w, cx)).child(
            div()
                .id(("page", self.page as usize))
                .flex_1()
                .min_h_0()
                .child(content)
                .overflow_y_scrollbar(),
        );
        layout::split(layout.rail, self.nav(layout, viewport.height, cx), body, cx)
            .key_context("Gallery")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &FindSection, w, cx| this.find_section(w, cx)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tnengine::core::i18n::Catalog;

    #[test]
    fn translations_cover_gallery_and_engine() {
        let mut catalog = Catalog::new(&LOCALES).unwrap();
        for lang in ["ru", "en"] {
            assert!(catalog.missing(lang).is_empty());
            catalog.select(Some(lang));
            for page in Page::ALL {
                let (_, name, desc) = page.info();
                for key in [name, desc] {
                    assert_ne!(catalog.text(key), key);
                }
            }
        }
    }

    #[test]
    fn layout_keeps_usable_width_at_every_scale() {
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
                for width in [375., 451., 540., 690., 859., 860., 1024., 1100., 1920.] {
                    let layout = Layout::new(px(width), t);
                    assert!(layout.content >= px(280.));
                    assert!(layout.content <= Layout::MAX_WIDTH);
                    assert!(layout.rail + layout.inset * 2. + layout.content <= px(width + 0.01));
                    assert!(layout.rail >= t.control + px(16.));
                }
            }
        }
    }
}
