use super::{Gallery, Layout, Page, playground::Example};
use tnengine::{
    components::{ActiveTheme, button::Button},
    gpui::{Div, Pixels, Stateful},
    prelude::*,
};

impl Gallery {
    pub(super) fn customize_button(&self, cx: &Context<Self>) -> Button {
        ui::button("customize-button", tr(cx, "gallery-customize-button"), cx)
            .icon(IconName::SlidersHorizontal)
            .on_click(cx.listener(|this, _, _, cx| this.open_example(Example::Button, cx)))
    }

    pub(super) fn controls(&self, width: Pixels, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let labels = preferences(cx)
            .switches
            .get("gallery.labels")
            .copied()
            .unwrap_or_default();
        let tools = ui::row(cx).flex_wrap().children(
            [
                (IconName::Bell, "gallery-notify"),
                (IconName::MessageSquare, "gallery-dialog"),
                (IconName::Settings2, "gallery-view-settings"),
            ]
            .into_iter()
            .map(|(icon, key)| {
                let button = if labels {
                    ui::button(key, tr(cx, key), cx).icon(icon)
                } else {
                    ui::icon_button(key, icon, tr(cx, key), cx)
                };
                button.on_click(cx.listener(move |this, _, w, cx| match key {
                    "gallery-notify" => ui::notify(tr(cx, "gallery-saved"), w, cx),
                    "gallery-dialog" => {
                        ui::confirm(tr(cx, "gallery-confirm-save"), w, cx, |w, cx| {
                            ui::notify(tr(cx, "gallery-saved"), w, cx)
                        })
                    }
                    _ => this.navigate(Page::Settings, cx),
                }))
            }),
        );
        let actions = [
            (
                ui::button("add", tr(cx, "gallery-add"), cx)
                    .primary()
                    .icon(IconName::Plus)
                    .on_click(|_, w, cx| ui::notify(tr(cx, "gallery-added"), w, cx)),
                ".primary()",
            ),
            (
                ui::button("edit", tr(cx, "gallery-edit"), cx)
                    .on_click(cx.listener(|this, _, _, cx| this.navigate(Page::Fields, cx))),
                "ui::button(…)",
            ),
            (
                ui::button("delete", tr(cx, "gallery-delete"), cx)
                    .danger()
                    .on_click(|_, w, cx| {
                        ui::confirm(tr(cx, "gallery-question"), w, cx, |w, cx| {
                            ui::notify(tr(cx, "gallery-confirmed"), w, cx)
                        })
                    }),
                ".danger()",
            ),
            (
                ui::button("disabled", tr(cx, "gallery-disabled"), cx).disabled(true),
                ".disabled(true)",
            ),
        ];
        let inner = width - t.padding * 2. - px(2.);
        let cell = t.caption * 9.25;
        let cols = if inner >= cell * 4. + t.padding * 3. {
            4
        } else if inner >= cell * 2. + t.padding {
            2
        } else {
            1
        };
        let buttons =
            div()
                .grid()
                .grid_cols(cols)
                .gap(t.padding)
                .children(actions.map(|(button, method)| {
                    ui::column(cx).min_w_0().items_center().child(button).child(
                        ui::caption(method, cx).font_family(cx.theme().mono_font_family.clone()),
                    )
                }));
        let labels = settings::switch_row("gallery.labels", tr(cx, "gallery-show-labels"), cx)
            .when(inner >= t.body * 26., |s| s.w(t.body * 13.));
        let sample = ui::card(cx)
            .gap(t.padding)
            .child(buttons)
            .child(ui::divider(cx))
            .child(
                ui::row(cx)
                    .flex_wrap()
                    .justify_between()
                    .child(ui::heading(tr(cx, "gallery-shortcuts"), cx))
                    .child(labels),
            )
            .child(tools);
        let theme = ui::column(cx)
            .gap_1()
            .child(ui::heading(tr(cx, "gallery-theme"), cx))
            .child(settings::mode_picker(cx))
            .child(settings::palette_picker(cx))
            .child(settings::accent_picker(cx));
        ui::column(cx)
            .gap(t.padding + t.gap)
            .child(sample)
            .child(theme)
    }

    pub(super) fn fields(&self, cx: &mut Context<Self>) -> Div {
        let query = self.search.read(cx).value().trim().to_lowercase();
        let matches = Page::ALL
            .into_iter()
            .filter(|p| tr(cx, p.info().1).to_lowercase().contains(&query))
            .collect::<Vec<_>>();
        let mut results = ui::row(cx).flex_wrap();
        if matches.is_empty() {
            results = results.justify_center().child(ui::state_view(
                ui::State::Empty,
                tr(cx, "gallery-help"),
                cx,
            ));
        }
        for page in matches {
            let (icon, key, _) = page.info();
            results = results.child(
                ui::button(("result", page as usize), tr(cx, key), cx)
                    .icon(icon)
                    .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx))),
            );
        }
        let form = ui::card(cx)
            .gap(tokens(cx).padding)
            .child(ui::field(
                tr(cx, "gallery-name-field"),
                ui::input(&self.name, cx).aria_label(tr(cx, "gallery-name-field")),
                cx,
            ))
            .child(settings::switch_row(
                "gallery.pin",
                tr(cx, "gallery-toggle"),
                cx,
            ))
            .child(
                ui::row(cx)
                    .flex_wrap()
                    .child(
                        ui::button("save", tr(cx, "gallery-save"), cx)
                            .primary()
                            .on_click(cx.listener(|this, _, w, cx| {
                                let value = this.name.read(cx).value();
                                let name = if value.trim().is_empty() {
                                    tr(cx, "gallery-untitled")
                                } else {
                                    value
                                };
                                ui::notify(format!("{} · {name}", tr(cx, "gallery-message")), w, cx)
                            })),
                    )
                    .child(
                        ui::button("clear-form", tr(cx, "gallery-clear"), cx)
                            .ghost()
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.name.update(cx, |field, cx| field.set_value("", w, cx));
                                update_preferences(w, cx, |p| {
                                    p.switches.remove("gallery.pin");
                                });
                            })),
                    ),
            );
        ui::column(cx)
            .gap(tokens(cx).padding)
            .child(ui::search(&self.search, cx).aria_label(tr(cx, "gallery-search")))
            .child(results)
            .child(ui::divider(cx))
            .child(ui::heading(tr(cx, "gallery-examples"), cx))
            .child(form)
    }

    pub(super) fn feedback_picker(&self, layout: Layout, cx: &Context<Self>) -> Stateful<Div> {
        use ui::State::*;
        let variants = [
            (Empty, "gallery-empty"),
            (Loading, "gallery-pending"),
            (Error, "gallery-failure"),
        ];
        let buttons = variants.map(|(state, label)| {
            ui::button(label, tr(cx, label), cx)
                .selected(self.feedback == state)
                .when(layout.short_header, |s| s.px(px(4.)).flex_grow(1.))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.feedback = state;
                    cx.notify();
                }))
        });
        ui::choice_group("states", tr(cx, "gallery-feedback"), buttons, cx)
            .when(layout.short_header, |s| s.w_full())
    }

    pub(super) fn feedback(&self, cx: &Context<Self>) -> Div {
        use ui::State::*;
        let message = match self.feedback {
            Empty => "gallery-empty-detail",
            Loading => "gallery-busy",
            Error => "gallery-failed",
        };
        let action = match self.feedback {
            Empty => ui::button("new-project", tr(cx, "gallery-create-project"), cx)
                .icon(IconName::Plus)
                .primary()
                .on_click(cx.listener(|this, _, _, cx| this.navigate(Page::Fields, cx))),
            Loading => ui::button("cancel-load", tr(cx, "tn-cancel"), cx).on_click(cx.listener(
                |this, _, _, cx| {
                    this.feedback = Empty;
                    cx.notify();
                },
            )),
            Error => ui::button("retry", tr(cx, "tn-retry"), cx)
                .icon(IconName::RotateCcw)
                .on_click(cx.listener(|this, _, w, cx| {
                    this.feedback = Empty;
                    cx.notify();
                    ui::notify(tr(cx, "gallery-again"), w, cx);
                })),
        };
        let t = tokens(cx);
        let preview = ui::card(cx).min_h(t.body * 16.).justify_center().child(
            ui::state_view(self.feedback, tr(cx, message), cx)
                .px_0()
                .child(action.mt(t.gap)),
        );
        ui::column(cx)
            .gap(t.padding)
            .child(preview)
            .child(ui::heading(tr(cx, "gallery-actions"), cx))
            .child(
                ui::row(cx)
                    .flex_wrap()
                    .child(
                        ui::button("notification", tr(cx, "gallery-notify"), cx)
                            .icon(IconName::Bell)
                            .on_click(|_, w, cx| ui::notify(tr(cx, "gallery-saved"), w, cx)),
                    )
                    .child(
                        ui::button("confirmation", tr(cx, "gallery-dialog"), cx)
                            .icon(IconName::MessageSquare)
                            .on_click(|_, w, cx| {
                                ui::confirm(tr(cx, "gallery-confirm-save"), w, cx, |w, cx| {
                                    ui::notify(tr(cx, "gallery-saved"), w, cx)
                                })
                            }),
                    ),
            )
    }
}
