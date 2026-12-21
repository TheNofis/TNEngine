//! Интерактивная галерея TNEngine.
mod appearance;
mod copy;
mod fields;
mod foundation;
mod layout_sample;
mod navigation;
mod playground;
mod samples;
mod search;

use navigation::{FindSection, Page, SwitchPane};
use playground::Playground;
use tnengine::{
    components::{WindowExt, scroll::ScrollableElement},
    gpui::{self, FocusHandle, KeyBinding, Pixels, ScrollHandle},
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
    short_header: bool,
    header_height: Pixels,
    rail: Pixels,
    inset: Pixels,
    content: Pixels,
    inspector: Option<Pixels>,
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
        let space = width - rail;
        let inset = if compact {
            (space / 26.).clamp(px(12.), px(20.))
        } else {
            (space / 26.).clamp(px(24.), px(44.))
        };
        let content = (space - inset * 2.).clamp(px(0.), Self::MAX_WIDTH);
        let inspector = (t.body * 18.).max(px(274.)) + t.gap;
        let preview = (t.body * 18.).max(px(288.));
        let short_header = content < t.body * 35.;
        Self {
            compact,
            short_header,
            header_height: t.control + px(if short_header { 16. } else { 30. }),
            rail,
            inset: (space - content) / 2.,
            content,
            inspector: (content >= inspector + preview).then_some(inspector),
        }
    }
}

struct Gallery {
    focus: FocusHandle,
    current_section: FocusHandle,
    content_focus: FocusHandle,
    row_focus: FocusHandle,
    setting: Option<&'static str>,
    feedback_focus: [FocusHandle; 3],
    layout_focus: [FocusHandle; 2],
    scroll: ScrollHandle,
    page: Page,
    copies: copy::Copies,
    playground: Entity<Playground>,
    fields: fields::Fields,
    feedback: ui::State,
    split: bool,
    sidebar_width: Pixels,
    archive: bool,
}

impl Gallery {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        focus.focus(w, cx);
        cx.on_focus_lost(w, |this, w, cx| {
            if !w.has_active_dialog(cx) {
                this.focus.focus(w, cx);
            }
        })
        .detach();
        let shortcut = if cfg!(target_os = "macos") {
            "cmd-k"
        } else {
            "ctrl-k"
        };
        cx.bind_keys([
            KeyBinding::new(shortcut, FindSection, Some("Gallery")),
            KeyBinding::new("f6", SwitchPane, Some("Gallery")),
            KeyBinding::new("shift-f6", SwitchPane, Some("Gallery")),
        ]);
        let scroll = ScrollHandle::default();
        let copies = copy::Copies::new(cx);
        copies.observe(cx);
        let playground = cx.new(|cx| Playground::new(scroll.clone(), copies.clone(), w, cx));
        Self {
            focus,
            current_section: cx.focus_handle(),
            content_focus: cx.focus_handle(),
            row_focus: cx.focus_handle().tab_stop(false),
            setting: None,
            feedback_focus: std::array::from_fn(|_| cx.focus_handle()),
            layout_focus: std::array::from_fn(|_| cx.focus_handle()),
            scroll,
            page: Page::Playground,
            copies,
            playground,
            fields: fields::Fields::new(w, cx),
            feedback: ui::State::Empty,
            split: true,
            sidebar_width: layout_sample::INITIAL_WIDTH,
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
        // В узком окне название настроек уже есть на панели. Сохраняем место
        // для сообщения о записи и кнопки повтора при крупном тексте.
        let compact_settings = layout.short_header && self.page == Page::Settings;
        if self.page != Page::Playground && !compact_settings {
            let (_, key, desc) = self.page.info();
            let header = ui::column(cx)
                .gap_1()
                .min_w_0()
                .max_w_full()
                .when(!layout.short_header, |s| {
                    s.child(ui::title(tr(cx, key), cx))
                })
                .child(div().text_color(t.colors.muted).child(tr(cx, desc)));
            let action = match self.page {
                Page::Foundation => {
                    Some(foundation::copy_palette(&self.copies, cx).into_any_element())
                }
                Page::Controls => Some(self.customize_button(cx).into_any_element()),
                Page::Feedback => Some(self.feedback_picker(layout, cx).into_any_element()),
                Page::Layout => Some(self.layout_picker(layout, cx).into_any_element()),
                _ => None,
            };
            content = if let Some(action) = action {
                content.child(
                    ui::row(cx)
                        .justify_between()
                        .flex_wrap()
                        .when(layout.short_header, |s| s.flex_col().items_start())
                        .child(header)
                        .child(action),
                )
            } else {
                content.child(header)
            };
        }
        match self.page {
            Page::Playground => content.child(self.playground.clone()),
            Page::Controls => content.child(self.controls(layout.content, cx)),
            Page::Fields => content.child(self.fields(layout.content, cx)),
            Page::Feedback => content.child(self.feedback(cx)),
            Page::Foundation => content.child(foundation::page(layout.content, &self.copies, cx)),
            Page::Layout => content.child(self.layout_sample(layout.content, cx)),
            Page::Settings => content.child(settings::page_with_rows(
                cx,
                ui::column(cx)
                    .child(ui::divider(cx))
                    .child(ui::heading(tr(cx, "gallery-custom"), cx))
                    .child(settings::switch_row(
                        "gallery.labels",
                        tr(cx, "gallery-show-labels"),
                        cx,
                    )),
                |key, row| row.when(self.setting == Some(key), |s| self.focus_row(s, cx)),
            )),
        }
    }
}

impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let viewport = w.viewport_size();
        let layout = Layout::new(viewport.width, t);
        // После перехода из поиска порядок Tab известен только у новой страницы.
        if self.content_focus.is_focused(w) {
            let target = self.setting.map(|_| self.row_focus.clone());
            let content = self.content_focus.clone();
            w.on_next_frame(move |w, cx| {
                if content.is_focused(w) {
                    if let Some(target) = target.filter(|target| target.is_rendered(w)) {
                        target.focus(w, cx);
                    }
                    w.focus_next(cx);
                }
            });
        }
        let content = ui::column(cx)
            .items_center()
            .px(layout.inset)
            .py(layout.inset.min(px(24.)))
            .w_full()
            .flex_shrink_0()
            .child(self.body(layout, cx));
        let area = div()
            .id(("page", self.page as usize))
            .role(gpui::Role::Main)
            .aria_label(tr(cx, self.page.info().1))
            .aria_description(tr(cx, self.page.info().2))
            .size_full()
            .track_focus(&self.content_focus)
            .tab_stop(false)
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .child(content);
        let body = layout::page(cx).child(self.toolbar(layout, w, cx)).child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .child(area)
                .vertical_scrollbar(&self.scroll),
        );
        layout::split(layout.rail, self.nav(layout, viewport.height, cx), body, cx)
            .child(self.copies.announcement(cx))
            .key_context("Gallery")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &FindSection, w, cx| this.find_section(w, cx)))
            .on_action(cx.listener(|this, _: &SwitchPane, w, cx| this.switch_pane(w, cx)))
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
            for example in playground::Example::ALL {
                let (_, key) = example.info();
                assert_ne!(catalog.text(key), key);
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
                let mut had_inspector = false;
                let mut had_full_header = false;
                for width in 375..=1920 {
                    let width = width as f32;
                    let layout = Layout::new(px(width), t);
                    assert!(layout.content >= px(280.));
                    assert!(layout.content >= t.control * 6. + px(6.) * 5.);
                    assert!(layout.content <= Layout::MAX_WIDTH);
                    assert!(layout.rail + layout.inset * 2. + layout.content <= px(width + 0.01));
                    assert!(layout.rail >= t.control + px(16.));
                    // При раскрытии меню центральная область сужается. Открытые
                    // в ряд элементы должны по-прежнему помещаться рядом.
                    assert!(!had_inspector || layout.inspector.is_some());
                    assert!(!had_full_header || !layout.short_header);
                    assert!(layout.compact || layout.inspector.is_some());
                    had_inspector = layout.inspector.is_some();
                    had_full_header = !layout.short_header;
                }
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod lifecycle;
