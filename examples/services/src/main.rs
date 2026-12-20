//! Таймер с проверкой полей, отменяемой задачей и системными командами.
mod system;

use std::{
    convert::Infallible,
    time::{Duration, Instant},
};
use tnengine::{
    components::{form::v_form, progress::ProgressCircle, scroll::ScrollableElement},
    gpui::{self, Div},
    prelude::*,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Task,
    Seconds,
}

fn schema() -> Form<Field> {
    Form::new()
        .field(Field::Task, "", [Rule::Required, Rule::MaxLength(60)])
        .field(
            Field::Seconds,
            "10",
            [Rule::Required, Rule::Integer { min: 1, max: 3600 }],
        )
}

struct Timer {
    fields: Entity<FormInputs<Field>>,
    countdown: Entity<Job<(), Infallible>>,
    title: String,
    desktop: Entity<desktop::Desktop>,
    autostart: Entity<desktop::AutostartSetting>,
    settings: bool,
}

impl Timer {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let fields = cx.new(|cx| FormInputs::new(schema(), w, cx));
        cx.observe(&fields, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&fields, w, |this, _, _: &FormSubmit, _, cx| this.start(cx))
            .detach();

        let countdown = cx.new(|_| Job::default());
        cx.observe(&countdown, |this, job, cx| {
            if matches!(job.read(cx).state(), JobState::Succeeded(()))
                && preferences(cx).switches.get("timer.notify") == Some(&true)
            {
                desktop::notify("timer", tr(cx, "timer-done"), this.title.clone(), cx);
            }
            cx.notify();
        })
        .detach();

        Self {
            fields,
            countdown,
            title: String::new(),
            desktop: Self::connect_desktop(w, cx),
            autostart: cx.new(desktop::AutostartSetting::new),
            settings: false,
        }
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        if self.countdown.read(cx).is_running() {
            return;
        }
        let form = self.fields.read(cx).form();
        let Ok(seconds) = form.value(Field::Seconds).trim().parse::<u64>() else {
            return;
        };
        self.title = form.value(Field::Task).trim().to_owned();
        let duration = Duration::from_secs(seconds);
        let executor = cx.background_executor().clone();
        self.countdown.update(cx, |job, cx| {
            job.start_async(cx, move |worker| {
                let executor = executor.clone();
                async move {
                    let started = Instant::now();
                    for step in 1..=100 {
                        let deadline = duration * step / 100;
                        let wait = deadline.saturating_sub(started.elapsed());
                        executor.timer(wait).await;
                        worker.report(step as u8);
                    }
                    Ok(())
                }
            });
        });
    }

    fn timer(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let card = ui::card(cx).gap(t.padding);
        let state = self.countdown.read(cx).state();
        if let JobState::Running(percent) = state {
            let percent = percent.unwrap_or_default();
            return card
                .items_center()
                .child(ui::heading(self.title.clone(), cx).max_w_full().truncate())
                .child(
                    ProgressCircle::new("elapsed")
                        .size(px(112.))
                        .color(t.colors.accent)
                        .value(f32::from(percent))
                        .accessibility_label(tr(cx, "timer-elapsed"))
                        .child(ui::heading(format!("{percent}%"), cx)),
                )
                .child(
                    ui::button("stop", tr(cx, "timer-stop"), cx)
                        .icon(IconName::Square)
                        .on_click(cx.listener(|this, _, _, cx| this.stop(cx))),
                );
        }
        let fields = self.fields.read(cx);
        let form = v_form()
            .child(fields.field(Field::Task, tr(cx, "timer-task"), cx))
            .child(fields.field(Field::Seconds, tr(cx, "timer-seconds"), cx));
        let message = match state {
            JobState::Succeeded(()) => Some(
                ui::row(cx)
                    .min_w_0()
                    .flex_1()
                    .text_color(t.colors.success)
                    .child(Icon::new(IconName::CircleCheck).small())
                    .child(div().min_w_0().child(tr(cx, "timer-done"))),
            ),
            JobState::Cancelled => Some(ui::caption(tr(cx, "timer-cancelled"), cx)),
            JobState::Panicked => Some(div().text_color(t.colors.danger).child(tr(cx, "tn-error"))),
            _ => None,
        };
        card.child(form).child(
            ui::row(cx)
                .flex_wrap()
                .justify_end()
                .children(message)
                .child(
                    ui::button("start", tr(cx, "timer-start"), cx)
                        .icon(IconName::Play)
                        .primary()
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.fields.update(cx, |fields, cx| fields.submit(w, cx))
                        })),
                ),
        )
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        self.countdown.update(cx, Job::cancel);
    }
}

impl Render for Timer {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let (heading, icon, action) = if self.settings {
            ("tn-settings", IconName::ArrowLeft, "timer-title")
        } else {
            ("timer-title", IconName::Settings, "tn-settings")
        };
        let header = ui::row(cx)
            .child(
                Icon::new(IconName::Timer)
                    .size(t.title)
                    .text_color(t.colors.accent),
            )
            .child(ui::title(tr(cx, heading), cx).flex_1())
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
                .child(self.timer(cx))
                .child(self.system_controls(cx))
        };
        let content = ui::column(cx)
            .mx_auto()
            .w_full()
            .max_w(px(720.))
            .p(t.padding)
            .gap(t.padding)
            .child(header)
            .child(body);
        let page = if self.settings { "settings" } else { "timer" };
        layout::page(cx).child(
            div()
                .id(page)
                .size_full()
                .child(content)
                .overflow_y_scrollbar(),
        )
    }
}

fn main() -> gpui::Result<()> {
    Application::new("TN Timer")
        .id("com.thenofis.tn-services")
        .version(env!("CARGO_PKG_VERSION"))
        .size(560., 600.)
        .min_size(375., 360.)
        .theme(Theme::new().palette(Palette::Slate).accent(Accent::Teal))
        .locale("en", include_str!("../locales/en.ftl"))
        .locale("ru", include_str!("../locales/ru.ftl"))
        .run(Timer::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tnengine::core::i18n::Catalog;

    #[test]
    fn only_valid_reminders_submit() {
        let mut form = schema();
        assert!(form.validate() == Err(Field::Task));
        form.set(Field::Task, "Перерыв");
        for invalid in ["", "-1", "0", "1.5", "3601"] {
            form.set(Field::Seconds, invalid);
            assert!(form.validate() == Err(Field::Seconds));
        }
        for seconds in ["1", "10", "3600"] {
            form.set(Field::Seconds, seconds);
            assert!(form.validate().is_ok());
        }
    }

    #[test]
    fn both_locales_cover_the_timer() {
        let catalog = Catalog::new(&[
            ("ru", include_str!("../locales/ru.ftl")),
            ("en", include_str!("../locales/en.ftl")),
        ])
        .unwrap();
        for locale in ["ru", "en"] {
            assert!(catalog.missing(locale).is_empty());
        }
    }
}
