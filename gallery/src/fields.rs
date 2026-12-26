//! Тестовая форма и поиск по разделам. Введённый текст остаётся в памяти окна.
use super::{Gallery, Page};
use tnengine::{
    components::{ActiveTheme, form::v_form},
    gpui::{Axis, Div, FontWeight, Pixels, SharedString},
    prelude::*,
};

const NAME: &str = "name";
const MAX_NAME: usize = 64;
const PIN: &str = "gallery.pin";

fn project_form() -> Form<&'static str> {
    Form::new().field(NAME, "", [Rule::MaxLength(MAX_NAME)])
}

fn display_name(name: &str, cx: &App) -> SharedString {
    match name.trim() {
        "" => tr(cx, "gallery-untitled"),
        name => name.to_owned().into(),
    }
}

pub(super) struct Fields {
    project: Entity<FormInputs<&'static str>>,
    search: Entity<InputState>,
}

impl Fields {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Gallery>) -> Self {
        let project = cx.new(|cx| FormInputs::new(project_form(), w, cx));
        let search = cx.new(|cx| InputState::new(w, cx));
        cx.observe(&project, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&project, w, |_, form, _: &FormSubmit, w, cx| {
            let name = display_name(form.read(cx).form().value(NAME), cx);
            if form.update(cx, |form, cx| form.accept(cx)).is_ok() {
                ui::notify(format!("{} · {name}", tr(cx, "gallery-message")), w, cx);
            }
        })
        .detach();
        cx.subscribe_in(
            &search,
            w,
            |this, _, event: &InputEvent, w, cx| match event {
                InputEvent::Change => cx.notify(),
                InputEvent::PressEnter { .. } => {
                    let first = this.fields.matches(cx).next();
                    if let Some((page, key)) = first {
                        this.open_match(page, key, w, cx);
                    }
                }
                _ => {}
            },
        )
        .detach();
        cx.observe_global_in::<ui::Translations>(w, |this, w, cx| {
            this.fields.placeholders(w, cx);
        })
        .detach();
        let fields = Self { project, search };
        fields.placeholders(w, cx);
        fields
    }

    fn placeholders(&self, w: &mut Window, cx: &mut App) {
        let name = self.project.read(cx).input(NAME).clone();
        for (field, key) in [
            (&self.search, "gallery-search"),
            (&name, "gallery-untitled"),
        ] {
            field.update(cx, |field, cx| field.set_placeholder(tr(cx, key), w, cx));
        }
    }

    fn matches<'a>(&self, cx: &'a App) -> impl Iterator<Item = (Page, &'static str)> + 'a {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let catalog = &cx.global::<ui::Translations>().0;
        Page::ALL
            .into_iter()
            .filter_map(move |page| page.match_key(&query, catalog).map(|key| (page, key)))
    }

    fn focus_name(&self, w: &mut Window, cx: &mut App) {
        self.project
            .read(cx)
            .input(NAME)
            .clone()
            .update(cx, |state, cx| state.focus(w, cx));
    }
}

impl Gallery {
    pub(super) fn edit_project(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.navigate(Page::Fields, cx);
        self.fields.focus_name(w, cx);
    }

    pub(super) fn fields(&self, width: Pixels, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let stacked = width < t.body * 40. + t.padding;
        div()
            .flex()
            .gap(t.padding + t.gap)
            .when(stacked, |s| s.flex_col())
            .when(!stacked, |s| s.items_start())
            .child(self.project_panel(cx).when(!stacked, |s| s.flex_1()))
            .child(self.section_search(cx).when(!stacked, |s| s.flex_1()))
    }

    fn project_panel(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let fields = self.fields.project.read(cx);
        let raw = fields.form().value(NAME);
        let count = raw.trim().chars().count();
        let pinned = preferences(cx).switches.get(PIN) == Some(&true);
        let menu = ui::row(cx)
            .bg(t.colors.control)
            .rounded(t.radius)
            .p(t.gap * 1.5)
            .child(
                Icon::new(IconName::Folder)
                    .size(t.heading)
                    .text_color(t.colors.accent),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .child(display_name(raw, cx)),
            )
            .when(pinned, |s| {
                s.child(
                    Icon::new(IconName::Pin)
                        .size(t.heading)
                        .text_color(t.colors.accent),
                )
            });
        let actions = ui::row(cx)
            .flex_wrap()
            .child(
                ui::button("save", tr(cx, "gallery-save"), cx)
                    .primary()
                    .icon(IconName::Save)
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.fields
                            .project
                            .update(cx, |form, cx| form.submit(w, cx));
                    })),
            )
            .child(
                ui::button("clear-form", tr(cx, "gallery-clear"), cx)
                    .ghost()
                    .disabled(raw.is_empty() && !pinned)
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.fields
                            .project
                            .update(cx, |form, cx| form.set(NAME, "", w, cx));
                        update_preferences(w, cx, |p| {
                            p.switches.remove(PIN);
                        });
                        this.fields.focus_name(w, cx);
                    })),
            );
        ui::card(cx)
            .min_w_0()
            .gap(t.padding)
            .child(
                ui::row(cx)
                    .justify_between()
                    .flex_wrap()
                    .child(ui::heading(tr(cx, "gallery-project"), cx))
                    .child(
                        counter(count, MAX_NAME, cx)
                            .when(count > MAX_NAME, |s| s.text_color(t.colors.danger)),
                    ),
            )
            .child(v_form().child(fields.field(NAME, tr(cx, "gallery-name-field"), cx)))
            .child(settings::switch_row(PIN, tr(cx, "gallery-toggle"), cx))
            .child(ui::divider(cx))
            .child(
                ui::column(cx)
                    .child(ui::caption(tr(cx, "gallery-menu-preview"), cx))
                    .child(menu),
            )
            .child(actions)
    }

    fn section_search(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let matches = self.fields.matches(cx).collect::<Vec<_>>();
        let mut results = ui::Toolbar::new("section-results")
            .axis(Axis::Vertical)
            .aria_label(tr(cx, "gallery-sections"))
            .flex()
            .flex_col()
            .gap(px(2.));
        if matches.is_empty() {
            results = results.child(
                ui::state_view(ui::State::Empty, tr(cx, "gallery-help"), cx)
                    .px_0()
                    .child(
                        ui::button("clear-search", tr(cx, "gallery-search-clear"), cx).on_click(
                            cx.listener(|this, _, w, cx| {
                                this.fields.search.update(cx, |field, cx| {
                                    field.set_value("", w, cx);
                                    field.focus(w, cx);
                                });
                            }),
                        ),
                    ),
            );
        }
        let count = matches.len();
        let filtered = count > 0 && !self.fields.search.read(cx).value().trim().is_empty();
        for (page, matched) in matches {
            let (icon, key, _) = page.info();
            let selected = page == self.page;
            let mut name = tr(cx, key);
            if matched != key {
                name = format!("{name} · {}", tr(cx, matched)).into();
            }
            let arrow = if selected {
                IconName::Check
            } else {
                IconName::ChevronRight
            };
            let row = ui::row(cx)
                .w_full()
                .text_color(if selected {
                    t.colors.accent
                } else {
                    t.colors.text
                })
                .child(Icon::new(icon).size(t.heading))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .font_weight(FontWeight::MEDIUM)
                        .child(name.clone()),
                )
                .child(Icon::new(arrow).size(t.body));
            results = results.child(
                tnengine::components::button::Button::new(("result", page as usize))
                    .ghost()
                    .h(t.control + t.gap)
                    .px(t.gap)
                    .w_full()
                    .accessibility_label(name)
                    .selected(selected)
                    .aria_selected(selected)
                    .when(selected, |s| s.bg(t.colors.selected))
                    .child(row)
                    .on_click(
                        cx.listener(move |this, _, w, cx| this.open_match(page, matched, w, cx)),
                    ),
            );
        }
        ui::card(cx)
            .min_w_0()
            .gap(t.padding)
            .child(
                ui::row(cx)
                    .justify_between()
                    .flex_wrap()
                    .child(ui::heading(tr(cx, "gallery-sections"), cx))
                    .child(counter(count, Page::ALL.len(), cx)),
            )
            .child(ui::search(&self.fields.search, cx).aria_label(tr(cx, "gallery-search")))
            .when(filtered, |s| {
                let mut args = FluentArgs::new();
                args.set("count", count);
                args.set("total", Page::ALL.len());
                s.child(ui::announcement(
                    "section-count",
                    tr_args(cx, "gallery-results", &args),
                ))
            })
            .child(results)
    }
}

fn counter(value: usize, total: usize, cx: &App) -> Div {
    ui::caption(format!("{value} / {total}"), cx).font_family(cx.theme().mono_font_family.clone())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tnengine::core::{ValidationError, i18n::Catalog};

    #[test]
    fn search_status_includes_the_match_count_and_total_in_both_languages() {
        let mut catalog = Catalog::new(&crate::LOCALES).unwrap();
        let mut args = FluentArgs::new();
        args.set("count", 1);
        args.set("total", Page::ALL.len());
        for (locale, title) in [("ru", "Найдено разделов"), ("en", "Matching sections")]
        {
            catalog.select(Some(locale));
            let status = catalog.format("gallery-results", Some(&args));
            assert!(status.starts_with(title));
            assert!(status.contains('1'));
            assert!(status.contains(&Page::ALL.len().to_string()));
        }
    }

    #[test]
    fn sample_allows_default_names_and_counts_unicode() {
        let mut form = project_form();
        assert!(form.validate().is_ok());
        form.set(NAME, format!("  {} ", "я".repeat(MAX_NAME)));
        assert!(form.validate().is_ok());
        form.set(NAME, "я".repeat(MAX_NAME + 1));
        assert_eq!(form.validate(), Err(NAME));
        assert_eq!(
            form.visible_error(NAME),
            Some(ValidationError::TooLong(MAX_NAME))
        );
        form.set(NAME, "Исправлено");
        assert_eq!(form.visible_error(NAME), None);
    }
}
