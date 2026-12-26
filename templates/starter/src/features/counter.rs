//! Счётчик хранит значение в окне. Настройка шага общая для двух экранов.
use crate::domain::Count;
use tnengine::{
    components::ActiveTheme,
    gpui::{Div, FontWeight, Role, SharedString},
    prelude::*,
};

const STEP: &str = "counter.step";

/// Переключатель шага для счётчика и страницы настроек.
pub fn step_picker(cx: &App) -> Div {
    settings::switch_row(STEP, tr(cx, "app-step"), cx)
}

fn count_label(key: &str, count: u32, cx: &App) -> SharedString {
    let mut args = FluentArgs::new();
    args.set("count", count);
    tr_args(cx, key, &args)
}

/// Основной экран приложения.
#[derive(Default)]
pub struct Counter(Count);

impl Counter {
    fn total(&self, cx: &App) -> Div {
        let t = tokens(cx);
        let value = self.0.value();
        let number = value.to_string();
        // Уменьшаем цифры, сохраняя высоту строки и положение кнопок.
        let max_size = t.body * 4.8;
        let size = max_size.min(px(420.) / number.len() as f32);
        ui::column(cx)
            .relative()
            .items_center()
            .gap_0()
            .child(
                div()
                    .text_size(size)
                    .line_height(max_size * 1.15)
                    .font_family(cx.theme().mono_font_family.clone())
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(number),
            )
            .child(
                div()
                    .text_size(t.heading)
                    .text_color(t.colors.muted)
                    .child(count_label("app-unit", value, cx)),
            )
            .child(ui::announcement(
                "total",
                count_label("app-total", value, cx),
            ))
    }

    fn actions(&self, cx: &Context<Self>) -> Div {
        let t = tokens(cx);
        let step = if preferences(cx).switches.get(STEP) == Some(&true) {
            5
        } else {
            1
        };
        let mut args = FluentArgs::new();
        args.set("step", step);
        let increment = ui::button("increment", tr_args(cx, "app-increment", &args), cx)
            .primary()
            .icon(IconName::Plus)
            .disabled(self.0.value() == u32::MAX)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.0.increment(step);
                cx.notify();
            }));
        let reset = if let Some(previous) = self.0.previous() {
            let label = count_label("app-restore-count", previous, cx);
            ui::button("clear", tr(cx, "app-restore"), cx)
                .icon(IconName::Undo2)
                .accessibility_label(label.clone())
                .tooltip(label)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.0.restore();
                    cx.notify();
                }))
        } else {
            ui::button("clear", tr(cx, "app-clear"), cx)
                .icon(IconName::RotateCcw)
                .disabled(self.0.value() == 0)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.0.clear();
                    cx.notify();
                }))
        };
        ui::row(cx).w_full().children(
            [increment, reset].map(|button| button.flex_1().px(px(4.)).h(t.control + t.gap)),
        )
    }
}

impl Render for Counter {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        // В низком окне карточка должна поместиться над доком целиком.
        let short = w.viewport_size().height < t.body * 28.;
        let controls = ui::card(cx)
            .w_full()
            .max_w(t.body * 25.)
            .p(t.padding * if short { 0.75 } else { 1.25 })
            .gap(if short { t.gap } else { t.padding })
            .child(self.total(cx).when(!short, |s| s.pb(t.gap)))
            .child(self.actions(cx))
            .child(ui::divider(cx))
            .child(step_picker(cx));
        layout::page(cx)
            .id("counter")
            .role(Role::Main)
            .aria_label(tr(cx, "app-counter"))
            .overflow_y_scroll()
            .child(
                ui::column(cx)
                    .min_h_full()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .px(layout::margin(cx))
                    .pt(layout::margin(cx))
                    .pb(layout::dock_space(cx))
                    .child(controls),
            )
    }
}
