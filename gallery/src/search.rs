//! Быстрый переход к разделам и образцам по названию или подписи элемента.
use crate::{Gallery, Page, playground::Example};
use std::cell::Cell;
use tnengine::{
    components::{
        WindowExt,
        command::{Command, CommandGroup, CommandItem, CommandState},
        kbd::Kbd,
    },
    core::i18n::Catalog,
    gpui::Div,
    prelude::*,
};

impl Page {
    // Используем подписи с самих экранов. Они остаются синхронны при смене языка.
    fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Playground => &["gallery-properties", "gallery-preview-width"],
            Self::Controls => &[
                "gallery-actions",
                "gallery-add",
                "gallery-edit",
                "gallery-delete",
                "gallery-notify",
                "gallery-dialog",
            ],
            Self::Fields => &["gallery-name-field", "gallery-toggle", "tn-search"],
            Self::Feedback => &[
                "gallery-empty",
                "gallery-failure",
                "gallery-pending",
                "tn-retry",
            ],
            Self::Foundation => &[
                "gallery-typography",
                "gallery-surfaces",
                "gallery-hex",
                "gallery-copy-palette",
            ],
            Self::Layout => &[
                "gallery-menu-width",
                "gallery-detail",
                "gallery-inbox",
                "gallery-archive",
            ],
            Self::Settings => &[
                "tn-appearance",
                "tn-mode",
                "tn-palette",
                "tn-accent",
                "tn-density",
                "tn-text-size",
                "gallery-font-size",
                "tn-animations",
                "tn-language",
                "tn-reset",
                "tn-about",
            ],
        }
    }

    pub(super) fn match_key(self, query: &str, catalog: &Catalog) -> Option<&'static str> {
        match_key(self.info().1, self.keywords(), query, catalog)
    }
}

fn match_key(
    name: &'static str,
    keywords: &[&'static str],
    query: &str,
    catalog: &Catalog,
) -> Option<&'static str> {
    std::iter::once(name)
        .chain(keywords.iter().copied())
        .find(|key| query.is_empty() || catalog.text(key).to_lowercase().contains(query))
}

impl Example {
    fn keywords(self) -> &'static [&'static str] {
        match self {
            Self::Card => &[
                "gallery-cover-height",
                "gallery-copy-svg",
                "gallery-lake",
                "gallery-show-size",
            ],
            Self::Button => &[
                "gallery-filled",
                "gallery-outline",
                "gallery-ghost",
                "gallery-button-label",
                "gallery-disabled",
            ],
            Self::Progress => &[
                "gallery-progress-style",
                "gallery-line",
                "gallery-circle",
                "gallery-percentage",
            ],
        }
    }
}

#[derive(Clone, Copy)]
enum Target {
    Section(Page),
    Sample(Example),
}

impl Target {
    // Command сохраняет индексы исходных групп даже после фильтрации.
    fn at(section: usize, row: usize) -> Option<Self> {
        match section {
            0 => Page::ALL.get(row).copied().map(Self::Section),
            1 => Example::ALL.get(row).copied().map(Self::Sample),
            _ => None,
        }
    }

    fn matched_label(self, query: &str, cx: &App) -> Option<&'static str> {
        let (name, keys) = match self {
            Self::Section(page) => (page.info().1, page.keywords()),
            Self::Sample(example) => (example.info().1, example.keywords()),
        };
        let catalog = &cx.global::<ui::Translations>().0;
        match_key(name, keys, &query.trim().to_lowercase(), catalog).filter(|key| *key != name)
    }
}

fn shortcuts(state: &CommandState, w: &mut Window, cx: &mut App) -> Div {
    let t = tokens(cx);
    let width = (w.viewport_size().width - px(32.)).min(px(500.));
    let query = state.query(cx);
    let matched = state
        .selected_index()
        .and_then(|index| Target::at(index.section, index.row))
        .and_then(|target| target.matched_label(&query, cx));
    let escape = if query.is_empty() {
        "tn-close"
    } else {
        "gallery-clear-query"
    };
    let hint = |key, action| {
        ui::row(cx)
            .gap(px(5.))
            .child(Kbd::label(key).outline())
            .child(ui::caption(tr(cx, action), cx))
    };
    let wide = width >= t.caption * 26.;
    let keys = ui::row(cx)
        .gap(t.padding)
        .when(state.matched_count() > 0, |row| {
            row.when(
                wide && matched.is_none() && state.matched_count() > 1,
                |s| s.child(hint("↑↓", "gallery-move-selection")),
            )
            .child(hint("Enter", "gallery-open"))
        })
        .child(hint("Esc", escape));
    ui::row(cx)
        .border_t_1()
        .border_color(t.colors.border)
        .px(t.gap * 1.5)
        .py(t.gap)
        .justify_end()
        .when_some(matched, |s, key| {
            s.justify_between()
                .when(!wide, |s| s.flex_col().items_end().gap_0())
                .child(
                    ui::caption(tr(cx, key), cx)
                        .child(ui::announcement("matched-label", tr(cx, key)))
                        .min_w_0()
                        .max_w_full()
                        .truncate(),
                )
        })
        .child(keys.flex_shrink_0())
}

impl Gallery {
    pub(super) fn focus_row(&self, row: Div, cx: &App) -> Div {
        let content = self.content_focus.clone();
        let scroll = self.scroll.clone();
        let margin = tokens(cx).gap;
        // Поиск меняет фокус программно. Показываем подпись и элемент
        // вместе, в том числе когда они переносятся на разные строки.
        row.track_focus(&self.row_focus)
            .tab_stop(false)
            .on_children_prepainted(move |children, w, cx| {
                if content.is_focused(w)
                    && let Some(bounds) = children.into_iter().reduce(|a, b| a.union(&b))
                {
                    let viewport = scroll.bounds();
                    if bounds.top() < viewport.top() + margin
                        || bounds.bottom() > viewport.bottom() - margin
                    {
                        let scroll = scroll.clone();
                        let mut offset = scroll.offset();
                        offset.y += viewport.center().y - bounds.center().y;
                        w.defer(cx, move |w, _| {
                            scroll.set_offset(offset);
                            w.refresh();
                        });
                    }
                }
            })
    }

    pub(super) fn open_match(
        &mut self,
        page: Page,
        key: &'static str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Переходы к образцам меняют только локальный вид. Поиск действий
        // никогда не нажимает кнопку и не меняет предпочтения пользователя.
        match key {
            "gallery-empty" => self.feedback = ui::State::Empty,
            "gallery-pending" => self.feedback = ui::State::Loading,
            "gallery-failure" | "tn-retry" => self.feedback = ui::State::Error,
            "gallery-inbox" | "gallery-archive" => {
                self.split = true;
                self.archive = key == "gallery-archive";
            }
            _ => {}
        }
        self.open_page(page, w, cx);
        if page == Page::Settings {
            self.setting = match key {
                "gallery-font-size" => Some("tn-text-size"),
                "tn-reset" => Some("tn-about"),
                "tn-settings" | "tn-appearance" => None,
                _ => Some(key),
            };
        }
    }

    pub(super) fn find_section(&self, w: &mut Window, cx: &mut Context<Self>) {
        if w.has_active_dialog(cx) {
            return;
        }
        ui::dismiss_message(w, cx);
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
                    .keywords(page.keywords().iter().map(|key| tr(cx, key)))
                    .icon(icon)
                    .checked(page == current)
            });
            let examples = Example::ALL.map(|example| {
                let (icon, key) = example.info();
                let name = tr(cx, key);
                CommandItem::new()
                    .keywords([format!("{} · {name}", tr(cx, "gallery-playground"))])
                    .keywords(example.keywords().iter().map(|key| tr(cx, key)))
                    .label(name)
                    .icon(icon)
                    .checked(current == Page::Playground && selected == example)
            });
            let view = view.clone();
            let search = state.downgrade();
            let command = Command::new(&state)
                .bordered(false)
                .rounded(tokens(cx).radius)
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
                        .py(tokens(cx).gap)
                })
                .footer(shortcuts)
                .on_confirm(move |index, w, cx| {
                    let Some(target) = Target::at(index.section, index.row) else {
                        return;
                    };
                    let matched = search
                        .upgrade()
                        .and_then(|state| target.matched_label(&state.read(cx).query(cx), cx));
                    w.close_dialog(cx);
                    let _ = view.update(cx, |this, cx| match target {
                        Target::Section(page) => {
                            this.open_match(page, matched.unwrap_or(page.info().1), w, cx)
                        }
                        Target::Sample(example) => {
                            this.open_example(example, w, cx);
                            if let Some(key) = matched {
                                this.playground
                                    .update(cx, |pg, cx| pg.show_variant(key, cx));
                            }
                        }
                    });
                });
            dialog
                .width((viewport.width - px(32.)).min(px(500.)))
                .close_button(false)
                .p_0()
                .rounded(tokens(cx).radius)
                .child(command)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::LOCALES;

    #[test]
    fn both_locales_resolve_navigation_terms_and_examples() {
        let mut catalog = Catalog::new(&LOCALES).unwrap();
        for (locale, font, language, error, archive, button) in [
            ("ru", "шрифт", "язык", "ошибка", "архив", "кнопка"),
            ("en", "font", "language", "error", "archive", "button"),
        ] {
            catalog.select(Some(locale));
            for page in Page::ALL {
                for key in page.keywords() {
                    assert_ne!(catalog.text(key), *key);
                }
                assert_eq!(page.match_key("", &catalog), Some(page.info().1));
            }
            for example in Example::ALL {
                for key in example.keywords() {
                    assert_ne!(catalog.text(key), *key);
                }
            }
            for (query, expected, key) in [
                (font, Page::Settings, "gallery-font-size"),
                (language, Page::Settings, "tn-language"),
                (error, Page::Feedback, "gallery-failure"),
                (archive, Page::Layout, "gallery-archive"),
                ("hex", Page::Foundation, "gallery-hex"),
            ] {
                let result = Page::ALL
                    .into_iter()
                    .find_map(|page| page.match_key(query, &catalog).map(|key| (page, key)));
                assert!(result == Some((expected, key)), "{locale} {query}");
            }
            for (query, sample, key) in [
                ("svg", Example::Card, "gallery-copy-svg"),
                (button, Example::Button, "gallery-button"),
            ] {
                assert_eq!(
                    match_key(sample.info().1, sample.keywords(), query, &catalog),
                    Some(key),
                );
            }
            assert!(
                Page::ALL
                    .iter()
                    .all(|page| page.match_key("zzz", &catalog).is_none())
            );
        }
    }
}
