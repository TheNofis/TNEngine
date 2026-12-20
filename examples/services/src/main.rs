//! Таймер с проверкой полей, отменяемой задачей и системными командами.
mod system;
mod view;

use std::{
    convert::Infallible,
    time::{Duration, Instant},
};
use tnengine::{
    gpui::{self, FocusHandle, Task},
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
    deadline: Instant,
    clock: Option<Task<()>>,
    action: FocusHandle,
    title: String,
    desktop: Entity<desktop::Desktop>,
    autostart: Entity<desktop::AutostartSetting>,
    settings: bool,
}

impl Timer {
    fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let fields = cx.new(|cx| FormInputs::new(schema(), w, cx));
        let task = fields.read(cx).input(Field::Task).clone();
        task.update(cx, |input, cx| {
            input.set_placeholder(tr(cx, "timer-example"), w, cx);
            input.focus(w, cx);
        });
        cx.observe_global_in::<ui::Translations>(w, move |_, w, cx| {
            task.update(cx, |input, cx| {
                input.set_placeholder(tr(cx, "timer-example"), w, cx)
            });
        })
        .detach();
        cx.observe(&fields, |_, _, cx| cx.notify()).detach();
        cx.subscribe_in(&fields, w, |this, _, _: &FormSubmit, w, cx| {
            this.start(w, cx)
        })
        .detach();

        let countdown = cx.new(|_| Job::default());
        cx.observe(&countdown, |this, job, cx| {
            if !job.read(cx).is_running() {
                this.clock = None;
            }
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
            deadline: Instant::now(),
            clock: None,
            action: cx.focus_handle(),
            title: String::new(),
            desktop: Self::connect_desktop(w, cx),
            autostart: cx.new(desktop::AutostartSetting::new),
            settings: false,
        }
    }

    fn start(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.countdown.read(cx).is_running() {
            return;
        }
        let form = self.fields.read(cx).form();
        let Ok(seconds) = form.value(Field::Seconds).trim().parse::<u64>() else {
            return;
        };
        self.title = form.value(Field::Task).trim().to_owned();
        if self
            .fields
            .update(cx, |fields, cx| fields.accept(cx))
            .is_err()
        {
            return;
        }
        self.action.focus(w, cx);
        let started = Instant::now();
        let duration = Duration::from_secs(seconds);
        self.deadline = started + duration;
        // У длинного таймера между двумя целыми процентами может пройти до 36 с.
        // Обновляем только представление. Завершением и отменой управляет Job.
        self.clock = Some(cx.spawn(async move |owner, cx| {
            for second in 1..seconds {
                let wait = Duration::from_secs(second).saturating_sub(started.elapsed());
                if wait.is_zero() {
                    continue;
                }
                cx.background_executor().timer(wait).await;
                let _ = owner.update(cx, |this, cx| {
                    if !this.settings {
                        cx.notify();
                    }
                });
            }
        }));
        let executor = cx.background_executor().clone();
        self.countdown.update(cx, |job, cx| {
            job.start_async(cx, move |worker| {
                let executor = executor.clone();
                async move {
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

    fn stop(&mut self, cx: &mut Context<Self>) {
        self.countdown.update(cx, Job::cancel);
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
