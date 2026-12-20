//! Панель редактирования выбранного примера.
use super::{Example, Playground, Style};
use tnengine::{
    components::slider::{Slider, SliderState},
    gpui::Div,
    prelude::*,
};

impl Playground {
    pub(super) fn properties(&self, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let header = ui::row(cx)
            .justify_between()
            .child(ui::heading(tr(cx, "gallery-properties"), cx))
            .child(
                ui::icon_button(
                    "reset-example",
                    IconName::RotateCcw,
                    tr(cx, "gallery-reset-example"),
                    cx,
                )
                .on_click(cx.listener(|this, _, w, cx| this.reset(w, cx))),
            );
        let panel = ui::panel(cx).min_w_0().gap(t.padding).child(header);
        match self.example {
            Example::Card => panel
                .child(text_field("gallery-cover-title", &self.title, cx))
                .child(slider("gallery-cover-height", &self.height, " px", cx))
                .child(ui::divider(cx))
                .child(toggle(
                    "gallery-show-size",
                    self.show_size,
                    |s, value| s.show_size = value,
                    cx,
                ))
                .child(toggle(
                    "gallery-action-icon",
                    self.copy_icon,
                    |s, value| s.copy_icon = value,
                    cx,
                )),
            Example::Button => {
                let variants = [
                    (Style::Filled, "gallery-filled"),
                    (Style::Outline, "gallery-outline"),
                    (Style::Ghost, "gallery-ghost"),
                ];
                panel
                    .child(text_field("gallery-button-label", &self.label, cx))
                    .child(choice(
                        "gallery-button-style",
                        &variants,
                        self.button.style,
                        |this, style| this.button.style = style,
                        cx,
                    ))
                    .child(ui::divider(cx))
                    .child(toggle(
                        "gallery-action-icon",
                        !self.button.hide_icon,
                        |s, value| s.button.hide_icon = !value,
                        cx,
                    ))
                    .child(toggle(
                        "gallery-disabled",
                        self.button.disabled,
                        |s, value| s.button.disabled = value,
                        cx,
                    ))
            }
            Example::Progress => panel
                .child(choice(
                    "gallery-progress-style",
                    &[(false, "gallery-line"), (true, "gallery-circle")],
                    self.circle,
                    |this, circle| this.circle = circle,
                    cx,
                ))
                .child(slider("gallery-progress-value", &self.progress, "%", cx))
                .child(ui::divider(cx))
                .child(toggle(
                    "gallery-percentage",
                    self.percent,
                    |s, value| s.percent = value,
                    cx,
                )),
        }
    }
}

fn text_field(key: &'static str, field: &Entity<InputState>, cx: &App) -> Div {
    let label = tr(cx, key);
    ui::field(
        label.clone(),
        ui::input(field, cx).aria_label(label).cleanable(true),
        cx,
    )
}

fn slider(key: &'static str, state: &Entity<SliderState>, unit: &'static str, cx: &App) -> Div {
    let value = state.read(cx).value().start();
    let label = tr(cx, key);
    let t = tokens(cx);
    ui::column(cx)
        .child(
            ui::row(cx)
                .flex_wrap()
                .justify_between()
                .child(label.clone())
                .child(ui::caption(format!("{value:.0}{unit}"), cx)),
        )
        .child(
            ui::row(cx).px_2().child(
                Slider::new(state)
                    .accessibility_label(label)
                    .bg(t.colors.accent)
                    .text_color(t.colors.text),
            ),
        )
}

fn choice<T: Copy + PartialEq + 'static>(
    label: &'static str,
    variants: &[(T, &'static str)],
    current: T,
    change: fn(&mut Playground, T),
    cx: &Context<Playground>,
) -> Div {
    let t = tokens(cx);
    let choices = ui::row(cx)
        .flex_wrap()
        .gap_1()
        .children(variants.iter().map(|&(value, key)| {
            ui::button(key, tr(cx, key), cx)
                .ghost()
                .bg(t.colors.control)
                .px_2()
                .selected(value == current)
                .aria_selected(value == current)
                .when(value == current, |s| {
                    s.bg(t.colors.selected).text_color(t.colors.accent)
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    change(this, value);
                    cx.notify();
                }))
        }));
    ui::field(tr(cx, label), choices, cx)
}

fn toggle(
    key: &'static str,
    checked: bool,
    change: fn(&mut Playground, bool),
    cx: &Context<Playground>,
) -> Div {
    let label = tr(cx, key);
    let control = ui::toggle(key, label.clone(), checked).on_change(cx.listener(
        move |this, value, _, cx| {
            change(this, *value);
            cx.notify();
        },
    ));
    ui::row(cx)
        .justify_between()
        .min_h(tokens(cx).body + px(10.))
        .child(div().min_w_0().child(label))
        .child(control)
}
