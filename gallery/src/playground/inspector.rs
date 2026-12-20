//! Панель редактирования выбранного примера.
use super::{Example, Playground, Style, option, stage_header};
use tnengine::{
    components::{
        ActiveTheme,
        slider::{Slider, SliderState},
    },
    gpui::{Div, FontWeight, Role},
    prelude::*,
};

impl Playground {
    pub(super) fn properties(&self, side_by_side: bool, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let header = stage_header(cx)
            .pr(t.gap)
            .child(ui::heading(tr(cx, "gallery-properties"), cx))
            .child(
                ui::row(cx)
                    .gap_1()
                    .when(!side_by_side, |s| {
                        s.child(
                            ui::icon_button(
                                "to-preview",
                                IconName::ArrowUp,
                                tr(cx, "gallery-to-preview"),
                                cx,
                            )
                            .track_focus(&self.to_preview)
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.to_inspector.focus(w, cx);
                                this.scroll.set_offset(Default::default());
                                cx.notify();
                            })),
                        )
                    })
                    .child(
                        ui::icon_button(
                            "reset-example",
                            IconName::RotateCcw,
                            tr(cx, "gallery-reset-example"),
                            cx,
                        )
                        .disabled(!self.modified(cx))
                        .on_click(cx.listener(|this, _, w, cx| this.reset(w, cx))),
                    ),
            );
        let panel = ui::panel(cx).min_w_0().gap(t.padding);
        let fields = match self.example {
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
        };
        ui::column(cx)
            .min_w_0()
            .gap_0()
            .bg(t.colors.surface)
            .child(header)
            .child(fields)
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
    let slider = state.read(cx);
    let value = slider.value().start();
    let label = tr(cx, key);
    let t = tokens(cx);
    let step = |increase| {
        let (icon, action, limit) = if increase {
            (
                IconName::Plus,
                "gallery-increase",
                value >= slider.max_value(),
            )
        } else {
            (
                IconName::Minus,
                "gallery-decrease",
                value <= slider.min_value(),
            )
        };
        let state = state.clone();
        ui::icon_button(
            (key, usize::from(increase)),
            icon,
            format!("{label} · {}", tr(cx, action)),
            cx,
        )
        .disabled(limit)
        .on_click(move |_, w, cx| {
            state.update(cx, |slider, cx| {
                let delta = slider.step_value();
                slider.step_thumb(false, if increase { delta } else { -delta }, w, cx);
            });
        })
    };
    ui::column(cx)
        .gap_1()
        .child(
            ui::row(cx)
                .flex_wrap()
                .justify_between()
                .child(div().font_weight(FontWeight::MEDIUM).child(label.clone()))
                .child(
                    ui::caption(format!("{value:.0}{unit}"), cx)
                        .font_family(cx.theme().mono_font_family.clone()),
                ),
        )
        .child(
            ui::row(cx)
                .child(step(false))
                .child(
                    ui::row(cx).flex_1().min_w_0().px_1().child(
                        Slider::new(state)
                            .accessibility_label(label.clone())
                            .bg(t.colors.accent)
                            .text_color(t.colors.text),
                    ),
                )
                .child(step(true)),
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
        .id(label)
        .role(Role::Group)
        .aria_label(tr(cx, label))
        .bg(t.colors.background)
        .rounded(t.panel_radius)
        .p(px(3.))
        .flex_wrap()
        .gap(px(2.))
        .children(variants.iter().map(|&(value, key)| {
            option(ui::button(key, tr(cx, key), cx), value == current, cx)
                .px(px(5.))
                .flex_grow(1.)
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
        .child(
            ui::row(cx)
                .id((key, 0usize))
                .min_h(tokens(cx).control)
                .min_w_0()
                .flex_1()
                .cursor_pointer()
                .child(div().min_w_0().child(label))
                .on_click(cx.listener(move |this, _, _, cx| {
                    change(this, !checked);
                    cx.notify();
                })),
        )
        .child(control)
}
