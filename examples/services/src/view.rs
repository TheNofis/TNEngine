//! Экран настройки напоминания и текущего отсчёта.
use super::{Field, Timer};
use std::time::{Duration, Instant};
use tnengine::{
    components::{ActiveTheme, form::v_form, progress::ProgressCircle, scroll::ScrollableElement},
    gpui::{Div, Pixels, Role},
    prelude::*,
};

const PRESETS: [(u64, &str); 4] = [
    (10, "timer-short"),
    (60, "timer-minute"),
    (300, "timer-break"),
    (1500, "timer-focus"),
];

fn remaining_time(duration: Duration) -> String {
    // Даже при остатке в долю секунды таймер ещё идёт.
    let seconds = duration.as_secs() + u64::from(duration.subsec_nanos() > 0);
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

impl Timer {
    fn presets(&self, cx: &Context<Self>) -> ui::Toolbar {
        let current = self
            .fields
            .read(cx)
            .form()
            .value(Field::Seconds)
            .trim()
            .parse::<u64>()
            .ok();
        let buttons = PRESETS.map(|(seconds, key)| {
            ui::button(key, tr(cx, key), cx)
                .px(px(4.))
                .flex_grow(1.)
                .selected(current == Some(seconds))
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.fields.update(cx, |fields, cx| {
                        fields.set(Field::Seconds, seconds.to_string(), w, cx);
                    });
                }))
        });
        ui::choice_pairs("presets", tr(cx, "timer-presets"), buttons, cx)
            .flex_grow(1.)
            .bg(tokens(cx).colors.background)
    }

    fn timer(&self, inset: Pixels, short: bool, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let card = ui::card(cx).gap(inset).p(inset);
        let state = self.countdown.read(cx).state();
        if let JobState::Running(percent) = state {
            let percent = percent.unwrap_or_default();
            let time = remaining_time(self.deadline.saturating_duration_since(Instant::now()));
            let label = tr(cx, "timer-remaining");
            let elapsed = tr(cx, "timer-elapsed");
            let dial = ui::column(cx)
                .items_center()
                .gap(t.gap * 0.7)
                .child(ui::caption(label.clone(), cx))
                .child(
                    ui::title(time.clone(), cx)
                        .text_size(t.title + px(4.))
                        .font_family(cx.theme().mono_font_family.clone()),
                )
                .child(ui::caption(format!("{elapsed} {percent}%"), cx));
            return card
                .items_center()
                .child(ui::heading(self.title.clone(), cx).max_w_full().truncate())
                .child(
                    ProgressCircle::new("elapsed")
                        .size(if short {
                            px(158.)
                        } else {
                            (t.body * 11.).clamp(px(152.), px(192.))
                        })
                        .color(t.colors.accent)
                        .value(f32::from(percent))
                        .accessibility_label(format!("{}. {label} {time} · {elapsed}", self.title))
                        .child(dial),
                )
                .child(
                    ui::button("stop", tr(cx, "timer-stop"), cx)
                        .track_focus(&self.action)
                        .icon(IconName::Square)
                        .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                );
        }
        let fields = self.fields.read(cx);
        let form = v_form()
            .child(fields.field(Field::Task, tr(cx, "timer-task"), cx))
            .child(fields.field(Field::Seconds, tr(cx, "timer-seconds"), cx));
        card.child(form).child(
            ui::row(cx)
                .flex_wrap()
                .gap(inset)
                .child(self.presets(cx))
                .child(
                    ui::button("start", tr(cx, "timer-start"), cx)
                        .track_focus(&self.action)
                        .icon(IconName::Play)
                        .primary()
                        .flex_grow(1.)
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.fields.update(cx, |fields, cx| fields.submit(w, cx))
                        })),
                ),
        )
    }
}

impl Render for Timer {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let short = w.viewport_size().height < px(450.);
        let inset = if short { t.gap.min(px(8.)) } else { t.padding };
        let (icon, action) = if self.settings {
            (IconName::ArrowLeft, "timer-title")
        } else {
            (IconName::Settings, "tn-settings")
        };
        // Результат виден сразу и не сдвигает кнопку повторного запуска.
        let title = ("timer-title", IconName::Timer, t.colors.accent);
        let (heading, symbol, tint) = match self.countdown.read(cx).state() {
            _ if self.settings => ("tn-settings", IconName::Settings, t.colors.accent),
            _ if self.fields.read(cx).form().is_dirty() => title,
            JobState::Succeeded(()) => ("timer-done", IconName::CircleCheck, t.colors.success),
            JobState::Cancelled => ("timer-cancelled", IconName::TimerOff, t.colors.muted),
            JobState::Panicked => ("tn-error", IconName::CircleAlert, t.colors.danger),
            _ => title,
        };
        let compact_title = w.viewport_size().width < t.title * 16.
            && matches!(heading, "timer-cancelled" | "tn-error");
        let result = match heading {
            "timer-done" | "timer-cancelled" | "tn-error" => {
                format!("{}. {}", tr(cx, heading), self.title)
            }
            _ => String::new(),
        };
        let header = ui::row(cx)
            .min_h(t.title * 1.6)
            .child(ui::announcement("timer-result", result))
            .child(Icon::new(symbol).size(t.title).text_color(tint))
            .child(
                ui::title(tr(cx, heading), cx)
                    .flex_1()
                    .when(compact_title, |s| s.text_size(t.heading)),
            )
            .child(
                ui::icon_button("navigate", icon, tr(cx, action), cx).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.settings = !this.settings;
                        cx.notify();
                    },
                )),
            );
        let body = if self.settings {
            settings::page(cx, self.autostart.clone())
        } else {
            ui::column(cx)
                .gap(t.padding)
                .child(self.timer(inset, short, cx))
                .child(self.system_controls(cx))
        };
        let content = ui::column(cx)
            .mx_auto()
            .w_full()
            .max_w(px(720.))
            .p(inset)
            .gap(inset)
            .child(header)
            .child(body);
        let page = if self.settings {
            "settings"
        } else if self.countdown.read(cx).is_running() {
            "running"
        } else {
            "timer"
        };
        layout::page(cx).child(
            div()
                .id(page)
                .role(Role::Main)
                .aria_label(tr(
                    cx,
                    if self.settings {
                        "tn-settings"
                    } else {
                        "timer-title"
                    },
                ))
                .size_full()
                .child(content)
                .overflow_y_scrollbar(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_rounds_up_until_time_is_up() {
        for (ms, expected) in [
            (0, "00:00"),
            (1, "00:01"),
            (1000, "00:01"),
            (59999, "01:00"),
            (60000, "01:00"),
            (60001, "01:01"),
            (3599999, "60:00"),
        ] {
            assert_eq!(remaining_time(Duration::from_millis(ms)), expected);
        }
    }

    #[test]
    fn presets_work_with_the_reminder_form() {
        let mut form = super::super::schema();
        form.set(Field::Task, "Перерыв");
        for (seconds, _) in PRESETS {
            form.set(Field::Seconds, seconds.to_string());
            assert!(form.validate().is_ok());
        }
    }
}
