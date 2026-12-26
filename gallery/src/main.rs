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
    gpui::{self, Anchor, FocusHandle, KeyBinding, Pixels, ScrollHandle},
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
        .theme(
            Theme::new()
                .palette(Palette::Slate)
                .accent(Accent::Coral)
                .mode(ThemeMode::System),
        )
        .size(1100., 760.)
        .min_size(375., 360.);
    for (lang, ftl) in LOCALES {
        app = app.locale(lang, ftl);
    }
    app.run(Gallery::new)
}

/// Все пороги примеров привязаны к ширине содержимого.
#[derive(Clone, Copy)]
struct Layout {
    /// В доке хватает места и разделам, и действиям.
    wide: bool,
    short_header: bool,
    inset: Pixels,
    content: Pixels,
    inspector: Option<Pixels>,
}

impl Layout {
    const MAX_WIDTH: Pixels = px(1120.);
    /// Просвет между образцом и парящей панелью свойств.
    const GUTTER: Pixels = px(24.);

    fn new(width: Pixels, t: ui::Tokens) -> Self {
        let inset = (width / 32.).clamp(px(12.), px(32.));
        let content = (width - inset * 2.).clamp(px(0.), Self::MAX_WIDTH);
        let inspector = (t.body * 20.).max(px(290.));
        let preview = (t.body * 18.).max(px(288.));
        Self {
            wide: width >= t.control * 17.,
            short_header: content < t.body * 35.,
            inset: (width - content) / 2.,
            content,
            inspector: (content >= inspector + Self::GUTTER + preview).then_some(inspector),
        }
    }

    /// Высота сцены, при которой экран конструктора заполняет окно без прокрутки.
    fn stage(window: Pixels, cx: &App) -> Pixels {
        window - Self::top(tokens(cx)) * 2. - header_height(cx) - layout::dock_space(cx)
    }

    fn top(t: ui::Tokens) -> Pixels {
        t.padding * 1.25
    }
}

/// Высота группы выбора вместе с её внутренним отступом.
fn header_height(cx: &App) -> Pixels {
    tokens(cx).control + px(8.)
}

struct Gallery {
    focus: FocusHandle,
    section_focus: [FocusHandle; Page::ALL.len()],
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
    /// Какие письма образца лежат в архиве.
    archived: [bool; layout_sample::LETTERS.len()],
    /// Образец кнопки, которая ждёт окончания работы.
    sync: samples::SyncState,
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
        let playground = cx.new(|cx| Playground::new(copies.clone(), w, cx));
        Self {
            focus,
            section_focus: std::array::from_fn(|_| cx.focus_handle()),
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
            archived: Default::default(),
            sync: samples::SyncState::Ready,
        }
    }

    fn header(&self, layout: Layout, cx: &mut Context<Self>) -> gpui::Div {
        let t = tokens(cx);
        let (_, key, desc) = self.page.info();
        let action = match self.page {
            Page::Playground => Some(
                self.playground
                    .update(cx, |pg, cx| pg.tabs(layout, cx).into_any_element()),
            ),
            Page::Foundation => Some(foundation::copy_palette(&self.copies, cx).into_any_element()),
            Page::Controls => Some(self.customize_button(cx).into_any_element()),
            Page::Feedback => Some(self.feedback_picker(layout, cx).into_any_element()),
            Page::Layout => Some(self.layout_picker(layout, cx).into_any_element()),
            Page::Fields | Page::Settings => None,
        };
        let text = ui::column(cx)
            .gap_0()
            .min_w_0()
            .child(ui::title(tr(cx, key), cx).truncate())
            // У конструктора пояснение заменяет сам образец.
            .when(self.page != Page::Playground && !layout.short_header, |s| {
                s.child(div().text_color(t.colors.muted).child(tr(cx, desc)))
            });
        let top = ui::row(cx)
            .w_full()
            .min_h(header_height(cx))
            .justify_between()
            .child(text)
            .when(!layout.wide, |s| {
                s.child(
                    ui::row(cx)
                        .gap_0()
                        .flex_shrink_0()
                        .children(self.actions(Anchor::TopRight, cx)),
                )
            });
        if layout.wide {
            top.children(action)
        } else {
            ui::column(cx)
                .w_full()
                .child(top)
                // Переход из поиска пропускает кнопки шапки и ведёт к содержимому.
                .when(self.setting.is_none(), |s| {
                    s.child(div().track_focus(&self.row_focus).tab_stop(false))
                })
                .children(action)
        }
    }

    fn body(&self, layout: Layout, w: &mut Window, cx: &mut Context<Self>) -> gpui::Div {
        let t = tokens(cx);
        let mut content = ui::column(cx)
            .w_full()
            .min_w_0()
            // Заголовок настроек стоит над своей колонкой, а не у края окна.
            .max_w(if self.page == Page::Settings {
                px(760.)
            } else {
                Layout::MAX_WIDTH
            })
            .gap(Layout::top(t))
            .flex_shrink_0();
        content = content.child(self.header(layout, cx));
        match self.page {
            Page::Playground => content.child(self.playground.clone()),
            Page::Controls => content.child(self.controls(layout.content, cx)),
            Page::Fields => content.child(self.fields(layout.content, cx)),
            Page::Feedback => content.child(self.feedback(layout.content, cx)),
            Page::Foundation => content
                .child(appearance::theme(layout.content, &self.copies, w, cx))
                .child(foundation::page(layout.content, &self.copies, cx)),
            Page::Layout => content.child(self.layout_sample(layout.content, w, cx)),
            Page::Settings => content.child(
                ui::card(cx)
                    .w_full()
                    .p(t.padding * 1.25)
                    .child(settings::page_with_rows(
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
            ),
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
            let target = self.row_focus.clone();
            let content = self.content_focus.clone();
            w.on_next_frame(move |w, cx| {
                if content.is_focused(w) {
                    if target.is_rendered(w) {
                        target.focus(w, cx);
                    }
                    w.focus_next(cx);
                }
            });
        }
        let content = ui::column(cx)
            .items_center()
            .px(layout.inset)
            .pt(Layout::top(t))
            .pb(layout::dock_space(cx))
            .w_full()
            .flex_shrink_0()
            .child(self.body(layout, w, cx));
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
        let body = div()
            .relative()
            .size_full()
            .child(area)
            .vertical_scrollbar(&self.scroll);
        let dock = self.dock(layout, cx);
        layout::docked(body, dock, cx)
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
                    assert!(layout.content >= px(350.));
                    // Все акценты помещаются в один ряд внутри карточки.
                    assert!(layout.content - t.padding * 2.5 >= t.control * 6.);
                    assert!(layout.content <= Layout::MAX_WIDTH);
                    assert!(layout.inset * 2. + layout.content <= px(width + 0.01));
                    // При расширении окна открытые в ряд элементы остаются рядом.
                    assert!(!had_inspector || layout.inspector.is_some());
                    assert!(!had_full_header || !layout.short_header);
                    had_inspector = layout.inspector.is_some();
                    had_full_header = !layout.short_header;
                }
            }
        }
    }
}

#[cfg(all(test, target_os = "linux"))]
mod lifecycle;
