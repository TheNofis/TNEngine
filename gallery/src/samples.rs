use super::{Gallery, Layout, Page, playground::Example};
use std::time::Duration;
use tnengine::{
    components::{ActiveTheme, button::Button, skeleton::Skeleton},
    gpui::{Div, Pixels, Task},
    prelude::*,
};

/// Ход работы у кнопки с ожиданием. Задача живёт вместе с состоянием.
pub(super) enum SyncState {
    Ready,
    Running(Task<()>),
    Done(#[allow(dead_code)] Task<()>),
}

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
        ui::raise(
            ui::button("customize-button", tr(cx, "gallery-customize-button"), cx),
            cx,
        )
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
        let sync = ui::button(
            "sync",
            tr(
                cx,
                match self.sync {
                    SyncState::Ready => "gallery-sync",
                    SyncState::Running(_) => "gallery-syncing",
                    SyncState::Done(_) => "gallery-synced",
                },
            ),
            cx,
        )
        .icon(if matches!(self.sync, SyncState::Done(_)) {
            IconName::Check
        } else {
            IconName::RefreshCw
        })
        .loading(matches!(self.sync, SyncState::Running(_)))
        .on_click(cx.listener(|this, _, _, cx| this.start_sync(cx)));
        let actions = [
            (
                ui::button("add", tr(cx, "gallery-add"), cx)
                    .primary()
                    .icon(IconName::Plus)
                    .on_click(|_, w, cx| ui::notify(tr(cx, "gallery-added"), w, cx)),
                "gallery-primary-use",
                ".primary()",
            ),
            (
                ui::button("edit", tr(cx, "gallery-edit"), cx)
                    .on_click(cx.listener(|this, _, w, cx| this.edit_project(w, cx))),
                "gallery-plain-use",
                "ui::button(…)",
            ),
            (sync, "gallery-loading-use", ".loading(true)"),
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
                "gallery-danger-use",
                ".danger()",
            ),
            (
                ui::button("disabled", tr(cx, "gallery-disabled"), cx).disabled(true),
                "gallery-disabled-use",
                ".disabled(true)",
            ),
        ];
        let gap = t.padding + t.gap;
        let half = (width - gap) / 2.;
        let wide = half >= t.body * 26. + t.padding * 2.;
        let rows = actions.map(|(button, purpose, method)| {
            ui::row(cx)
                .gap(t.padding)
                .py(t.gap)
                .child(
                    div()
                        .flex()
                        .w(t.body * 11.)
                        .flex_shrink_0()
                        .child(button.max_w_full()),
                )
                .child(
                    ui::column(cx)
                        .gap(px(2.))
                        .min_w_0()
                        .flex_1()
                        .child(tr(cx, purpose))
                        .child(
                            ui::caption(method, cx)
                                .truncate()
                                .font_family(cx.theme().mono_font_family.clone()),
                        ),
                )
        });
        let actions = ui::card(cx)
            .min_w_0()
            .justify_between()
            .child(ui::heading(tr(cx, "gallery-actions"), cx))
            .children(rows);
        let icons = ui::card(cx)
            .gap(t.padding * 0.75)
            .child(ui::heading(tr(cx, "gallery-shortcuts"), cx))
            .child(tools)
            .child(settings::switch_row(
                "gallery.labels",
                tr(cx, "gallery-show-labels"),
                cx,
            ));
        let theme = ui::card(cx)
            .gap_1()
            .child(ui::heading(tr(cx, "gallery-theme"), cx))
            .child(settings::mode_picker(cx))
            .child(settings::palette_picker(cx))
            .child(settings::accent_picker(cx));
        let side = ui::column(cx).min_w_0().gap(gap).child(icons).child(theme);
        div()
            .flex()
            .gap(gap)
            .when(!wide, |s| s.flex_col())
            .child(actions.when(wide, |s| s.w(half)))
            .child(side.when(wide, |s| s.w(half)))
    }

    /// Имитирует долгую операцию: ожидание, затем короткое подтверждение.
    fn start_sync(&mut self, cx: &mut Context<Self>) {
        let work = cx.spawn(async move |this, cx| {
            let step = Duration::from_secs(2);
            cx.background_executor().timer(step).await;
            let _ = this.update(cx, |this, cx| {
                // Задача сменяет владельца, чтобы не прервать саму себя.
                if let SyncState::Running(task) =
                    std::mem::replace(&mut this.sync, SyncState::Ready)
                {
                    this.sync = SyncState::Done(task);
                }
                cx.notify();
            });
            cx.background_executor().timer(step).await;
            let _ = this.update(cx, |this, cx| {
                this.sync = SyncState::Ready;
                cx.notify();
            });
        });
        self.sync = SyncState::Running(work);
        cx.notify();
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
        let group = ui::choice_group("states", tr(cx, "gallery-feedback"), buttons, cx);
        ui::raise(group, cx).when(layout.short_header, |s| s.w_full())
    }

    pub(super) fn feedback(&self, width: Pixels, cx: &Context<Self>) -> Div {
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
        let view = ui::state_view(self.feedback, tr(cx, message), cx)
            .p_0()
            .child(action.mt(t.gap));
        let wide = width >= t.body * 44.;
        let preview = ui::card(cx)
            .relative()
            .h(t.body * 21.)
            .justify_center()
            // Очертания списка показывают, что появится на месте сообщения.
            .when(wide && self.feedback == Loading, |s| {
                s.child(ghost_rows(cx))
            })
            .child(view);
        let messages = [
            (
                IconName::Bell,
                "gallery-notify",
                "gallery-notify-use",
                ui::button("notification", tr(cx, "gallery-show"), cx)
                    .on_click(|_, w, cx| ui::notify(tr(cx, "gallery-saved"), w, cx)),
            ),
            (
                IconName::MessageSquare,
                "gallery-dialog",
                "gallery-dialog-use",
                ui::button("confirmation", tr(cx, "gallery-show"), cx)
                    .on_click(|_, w, cx| confirm_save(w, cx)),
            ),
        ]
        .map(|(icon, title, detail, button)| {
            let label = format!("{} · {}", tr(cx, "gallery-show"), tr(cx, title));
            ui::card(cx)
                .min_w_0()
                .when(wide, |s| s.flex_1())
                .flex_row()
                .items_center()
                .gap(t.padding * 0.75)
                .child(ui::badge(
                    Icon::new(icon).size(t.heading),
                    t.colors.accent,
                    cx,
                ))
                .child(
                    ui::column(cx)
                        .gap(px(2.))
                        .min_w_0()
                        .flex_1()
                        .child(ui::heading(tr(cx, title), cx))
                        .child(ui::caption(tr(cx, detail), cx)),
                )
                .child(button.accessibility_label(label).flex_shrink_0())
        });
        ui::column(cx).gap(t.padding + t.gap).child(preview).child(
            div()
                .flex()
                .gap(t.padding + t.gap)
                .when(!wide, |s| s.flex_col())
                .children(messages),
        )
    }
}

/// Очертания строк по краям карточки. Середину занимает сообщение.
/// Без анимаций они неподвижны.
fn ghost_rows(cx: &App) -> Div {
    let t = tokens(cx);
    let bar = |width: Pixels, height: Pixels| {
        let shape = div().w(width).h(height).flex_shrink_0().rounded_full();
        if t.animations {
            shape.child(
                Skeleton::new()
                    .size_full()
                    .rounded_full()
                    .bg(t.colors.border),
            )
        } else {
            shape.bg(t.colors.control)
        }
    };
    ui::column(cx)
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .p(t.padding)
        .justify_between()
        .children([11., 8., 13., 9., 10.].map(|width| {
            ui::row(cx)
                .gap(t.padding * 0.6)
                .child(bar(t.control, t.control))
                .child(
                    ui::column(cx)
                        .flex_1()
                        .child(bar(t.body * (width * 0.6), t.gap))
                        .child(bar(t.body * width, t.gap)),
                )
                .child(bar(t.control * 1.8, t.control * 0.7))
        }))
}
