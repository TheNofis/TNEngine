use super::{Gallery, Layout, Page, playground::Example};
use tnengine::{
    components::{ActiveTheme, button::Button},
    gpui::{Div, Pixels},
    prelude::*,
};

fn confirm_save(w: &mut Window, cx: &mut App) {
    ui::confirm_with(
        tr(cx, "gallery-confirm-save"),
        Some(tr(cx, "gallery-sample-detail")),
        |cx| ui::button("gallery-save", tr(cx, "gallery-save"), cx).primary(),
        w,
        cx,
        |w, cx| ui::notify(tr(cx, "gallery-saved"), w, cx),
    );
}

impl Gallery {
    pub(super) fn customize_button(&self, cx: &Context<Self>) -> Button {
        ui::button("customize-button", tr(cx, "gallery-customize-button"), cx)
            .icon(IconName::SlidersHorizontal)
            .on_click(cx.listener(|this, _, w, cx| this.open_example(Example::Button, w, cx)))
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
                    "gallery-dialog" => confirm_save(w, cx),
                    _ => this.open_page(Page::Settings, w, cx),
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
                    .on_click(cx.listener(|this, _, w, cx| this.edit_project(w, cx))),
                "ui::button(…)",
            ),
            (
                ui::button("delete", tr(cx, "gallery-delete"), cx)
                    .danger()
                    .on_click(|_, w, cx| {
                        ui::confirm_with(
                            tr(cx, "gallery-question"),
                            Some(tr(cx, "gallery-sample-detail")),
                            |cx| {
                                ui::button("gallery-delete", tr(cx, "gallery-delete"), cx).danger()
                            },
                            w,
                            cx,
                            |w, cx| ui::notify(tr(cx, "gallery-confirmed"), w, cx),
                        )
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

    pub(super) fn feedback_picker(&self, layout: Layout, cx: &Context<Self>) -> ui::Toolbar {
        use ui::State::*;
        let variants = [
            (Empty, "gallery-empty"),
            (Loading, "gallery-pending"),
            (Error, "gallery-failure"),
        ];
        let buttons = variants.map(|(state, label)| {
            ui::button(label, tr(cx, label), cx)
                .selected(self.feedback == state)
                .track_focus(&self.feedback_focus[state as usize])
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
        // Кнопка остаётся в том же месте. Стабильный id сохраняет фокус
        // при переходе от отмены или повтора к созданию проекта.
        let button = |label| ui::button("state-action", tr(cx, label), cx);
        let action = match self.feedback {
            Empty => button("gallery-create-project")
                .icon(IconName::Plus)
                .primary()
                .on_click(cx.listener(|this, _, w, cx| this.edit_project(w, cx))),
            Loading => button("tn-cancel").on_click(cx.listener(|this, _, _, cx| {
                this.feedback = Empty;
                cx.notify();
            })),
            Error => button("tn-retry")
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
                            .on_click(|_, w, cx| confirm_save(w, cx)),
                    ),
            )
    }
}
