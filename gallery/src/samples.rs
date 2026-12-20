use super::{Gallery, Page};
use tnengine::{
    gpui::{App, ClipboardItem, Div, Hsla, Pixels},
    prelude::*,
};

impl Gallery {
    pub(super) fn controls(&self, cx: &mut Context<Self>) -> Div {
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
                    _ => {
                        this.page = Page::Settings;
                        cx.notify();
                    }
                }))
            }),
        );
        let actions = ui::row(cx)
            .flex_wrap()
            .child(
                ui::button("add", tr(cx, "gallery-add"), cx)
                    .primary()
                    .icon(IconName::Plus)
                    .on_click(|_, w, cx| ui::notify(tr(cx, "gallery-added"), w, cx)),
            )
            .child(
                ui::button("edit", tr(cx, "gallery-edit"), cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.page = Page::Fields;
                        cx.notify();
                    },
                )),
            )
            .child(
                ui::button("delete", tr(cx, "gallery-delete"), cx)
                    .danger()
                    .on_click(|_, w, cx| {
                        ui::confirm(tr(cx, "gallery-question"), w, cx, |w, cx| {
                            ui::notify(tr(cx, "gallery-confirmed"), w, cx)
                        })
                    }),
            )
            .child(ui::button("disabled", tr(cx, "gallery-disabled"), cx).disabled(true));
        let sample = ui::card(cx)
            .p(t.padding + px(6.))
            .gap(t.padding)
            .child(actions)
            .child(ui::divider(cx))
            .child(
                ui::row(cx)
                    .flex_wrap()
                    .justify_between()
                    .child(ui::caption(tr(cx, "gallery-shortcuts"), cx))
                    .child(tools),
            );
        let theme = ui::column(cx)
            .gap_1()
            .child(ui::heading(tr(cx, "gallery-theme"), cx))
            .child(settings::mode_picker(cx))
            .child(ui::divider(cx))
            .child(settings::palette_picker(cx))
            .child(ui::divider(cx))
            .child(settings::accent_picker(cx));
        ui::column(cx).gap(px(30.)).child(sample).child(theme)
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
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.page = page;
                        cx.notify();
                    })),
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

    pub(super) fn feedback(&self, cx: &mut Context<Self>) -> Div {
        use ui::State::*;
        let variants = [
            (Empty, "gallery-empty"),
            (Loading, "gallery-pending"),
            (Error, "gallery-failure"),
        ];
        let choices =
            ui::row(cx)
                .flex_wrap()
                .children(variants.into_iter().map(|(state, label)| {
                    ui::button(label, tr(cx, label), cx)
                        .when(self.feedback == state, |s| s.primary())
                        .aria_selected(state == self.feedback)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.feedback = state;
                            cx.notify();
                        }))
                }));
        let message = match self.feedback {
            Empty => "gallery-empty-detail",
            Loading => "gallery-busy",
            Error => "gallery-failed",
        };
        let preview = ui::panel(cx)
            .min_h(px(210.))
            .rounded(tokens(cx).panel_radius)
            .justify_center()
            .child(ui::state_view(self.feedback, tr(cx, message), cx).when(
                self.feedback == Error,
                |s| {
                    s.child(
                        ui::button("retry", tr(cx, "tn-retry"), cx).on_click(cx.listener(
                            |this, _, w, cx| {
                                this.feedback = Empty;
                                cx.notify();
                                ui::notify(tr(cx, "gallery-again"), w, cx);
                            },
                        )),
                    )
                },
            ));
        ui::column(cx)
            .gap(tokens(cx).padding)
            .child(choices)
            .child(preview)
            .child(ui::divider(cx))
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

    pub(super) fn layout_sample(&self, width: Pixels, cx: &mut Context<Self>) -> Div {
        let controls = ui::row(cx).flex_wrap().children(
            [(false, "gallery-one"), (true, "gallery-two")]
                .into_iter()
                .map(|(two, key)| {
                    ui::button(key, tr(cx, key), cx)
                        .when(self.split == two, |s| s.primary())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.split = two;
                            cx.notify();
                        }))
                }),
        );
        let detail = ui::panel(cx)
            .size_full()
            .items_center()
            .justify_center()
            .child(
                Icon::new(if self.archive {
                    IconName::Archive
                } else {
                    IconName::Inbox
                })
                .large()
                .text_color(tokens(cx).colors.accent),
            )
            .child(ui::heading(
                tr(
                    cx,
                    if self.archive {
                        "gallery-archive"
                    } else {
                        "gallery-inbox"
                    },
                ),
                cx,
            ))
            .child(ui::caption(tr(cx, "gallery-detail"), cx));
        let content = if self.split {
            let compact = width < tokens(cx).body * 26.;
            let side = layout::sidebar(cx)
                .when(compact, |s| s.items_center().px_2())
                .children(
                    [
                        (false, "gallery-inbox", IconName::Inbox),
                        (true, "gallery-archive", IconName::Archive),
                    ]
                    .into_iter()
                    .map(|(archive, key, icon)| {
                        let selected = self.archive == archive;
                        let button = if compact {
                            ui::icon_button(key, icon, tr(cx, key), cx)
                                .aria_selected(selected)
                                .when(selected, |s| {
                                    s.bg(tokens(cx).colors.selected)
                                        .text_color(tokens(cx).colors.accent)
                                })
                        } else {
                            layout::nav_item(key, icon, tr(cx, key), selected, cx)
                        };
                        button.on_click(cx.listener(move |this, _, _, cx| {
                            this.archive = archive;
                            cx.notify();
                        }))
                    }),
                );
            layout::split(if compact { px(64.) } else { px(190.) }, side, detail, cx)
        } else {
            layout::page(cx).child(detail)
        };
        ui::column(cx)
            .gap(tokens(cx).padding)
            .child(controls)
            .child(
                div()
                    .h(px(310.))
                    .rounded(tokens(cx).panel_radius)
                    .overflow_hidden()
                    .border_1()
                    .border_color(tokens(cx).colors.border)
                    .child(content),
            )
    }
}

pub(super) fn hex(color: Hsla) -> String {
    let c = color.to_rgb();
    let [r, g, b] = [c.r, c.g, c.b].map(|v| (v * 255.).round() as u8);
    format!("#{r:02X}{g:02X}{b:02X}")
}

pub(super) fn foundation(width: Pixels, cx: &App) -> Div {
    let t = tokens(cx);
    let c = t.colors;
    let cols = ((width + t.padding) / (t.body * 10. + t.padding))
        .floor()
        .clamp(1., 5.) as u16;
    let swatches = div().grid().grid_cols(cols).gap(t.padding).children(
        [
            ("background", c.background),
            ("surface", c.surface),
            ("sidebar", c.sidebar),
            ("control", c.control),
            ("hover", c.hover),
            ("border", c.border),
            ("text", c.text),
            ("muted", c.muted),
            ("accent", c.accent),
            ("success", c.success),
            ("warning", c.warning),
            ("danger", c.danger),
        ]
        .into_iter()
        .map(|(label, color)| {
            let value = hex(color);
            ui::column(cx)
                .min_w_0()
                .gap_1()
                .child(
                    div()
                        .h(px(40.))
                        .rounded(t.radius)
                        .bg(color)
                        .border_1()
                        .border_color(c.border),
                )
                .child(
                    ui::row(cx)
                        .justify_between()
                        .child(
                            ui::column(cx)
                                .gap_0()
                                .child(label)
                                .child(ui::caption(value.clone(), cx)),
                        )
                        .child(
                            ui::icon_button(label, IconName::Copy, tr(cx, "gallery-copy"), cx)
                                .on_click(move |_, w, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(value.clone()));
                                    ui::notify(
                                        format!("{} · {value}", tr(cx, "gallery-copied")),
                                        w,
                                        cx,
                                    );
                                }),
                        ),
                )
        }),
    );
    let type_examples = ui::column(cx)
        .gap(t.padding)
        .child(ui::title(tr(cx, "gallery-title"), cx))
        .child(ui::heading(tr(cx, "gallery-heading"), cx))
        .child(tr(cx, "gallery-body"))
        .child(ui::caption(tr(cx, "gallery-caption"), cx));
    ui::column(cx)
        .gap(t.padding)
        .child(ui::heading(tr(cx, "gallery-colors"), cx))
        .child(swatches)
        .child(ui::divider(cx))
        .child(ui::heading(tr(cx, "gallery-typography"), cx))
        .child(type_examples)
}
