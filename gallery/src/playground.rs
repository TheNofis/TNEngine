//! У каждого примера свои поля. Переключение образца не пересоздаёт их.
mod appearance;
mod preview;

use super::Layout;
use std::sync::Arc;
use tnengine::{
    components::slider::{Slider, SliderEvent, SliderState},
    gpui::{Div, Image, Pixels, SharedString},
    prelude::*,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Example {
    Card,
    Button,
    Progress,
}

impl Example {
    pub(super) const ALL: [Self; 3] = [Self::Card, Self::Button, Self::Progress];

    pub(super) fn info(self) -> (IconName, &'static str) {
        match self {
            Self::Card => (IconName::Image, "gallery-card"),
            Self::Button => (IconName::MousePointerClick, "gallery-button"),
            Self::Progress => (IconName::CircleDashed, "gallery-progress"),
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Style {
    #[default]
    Filled,
    Outline,
    Ghost,
}

#[derive(Default)]
struct ButtonOptions {
    style: Style,
    hide_icon: bool,
    disabled: bool,
    clicks: u32,
}

pub(super) struct Playground {
    example: Example,
    title: Entity<InputState>,
    height: Entity<SliderState>,
    show_size: bool,
    copy_icon: bool,
    cover: Arc<Image>,
    label: Entity<InputState>,
    button: ButtonOptions,
    progress: Entity<SliderState>,
    circle: bool,
    percent: bool,
}

const HEIGHT: f32 = 152.;
const PROGRESS: f32 = 65.;

impl Playground {
    pub(super) fn new(w: &mut Window, cx: &mut Context<Self>) -> Self {
        let title = cx.new(|cx| InputState::new(w, cx).placeholder(tr(cx, "gallery-lake")));
        let label = cx.new(|cx| InputState::new(w, cx).placeholder(tr(cx, "gallery-save")));
        for input in [&title, &label] {
            cx.subscribe(input, |_, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            })
            .detach();
        }
        let height = cx.new(|_| {
            SliderState::new()
                .min(88.)
                .max(216.)
                .step(4.)
                .default_value(HEIGHT)
        });
        let progress = cx.new(|_| SliderState::new().step(1.).default_value(PROGRESS));
        for slider in [&height, &progress] {
            cx.subscribe(slider, |_, _, event: &SliderEvent, cx| {
                if matches!(event, SliderEvent::Change(_)) {
                    cx.notify();
                }
            })
            .detach();
        }
        cx.observe_global_in::<ui::Translations>(w, |this, w, cx| {
            for (field, key) in [(&this.title, "gallery-lake"), (&this.label, "gallery-save")] {
                field.update(cx, |input, cx| input.set_placeholder(tr(cx, key), w, cx));
            }
        })
        .detach();
        let mut accent = preferences(cx).theme.accent;
        cx.observe_global::<ui::Tokens>(move |this, cx| {
            let selected = preferences(cx).theme.accent;
            if accent != selected {
                accent = selected;
                this.cover = preview::cover(accent);
            }
            cx.notify();
        })
        .detach();
        Self {
            example: Example::Card,
            title,
            height,
            show_size: true,
            copy_icon: true,
            cover: preview::cover(accent),
            label,
            button: ButtonOptions::default(),
            progress,
            circle: false,
            percent: true,
        }
    }

    pub(super) fn select(&mut self, example: Example, cx: &mut Context<Self>) {
        self.example = example;
        cx.notify();
    }

    fn reset(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        match self.example {
            Example::Card => {
                self.title
                    .update(cx, |field, cx| field.set_value("", w, cx));
                self.height
                    .update(cx, |slider, cx| slider.set_value(HEIGHT, w, cx));
                self.show_size = true;
                self.copy_icon = true;
            }
            Example::Button => {
                self.label
                    .update(cx, |field, cx| field.set_value("", w, cx));
                self.button = ButtonOptions::default();
            }
            Example::Progress => {
                self.progress
                    .update(cx, |slider, cx| slider.set_value(PROGRESS, w, cx));
                self.circle = false;
                self.percent = true;
            }
        }
        cx.notify();
    }

    fn header(&self, width: Pixels, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let show_icons = width >= t.body * 29.;
        let tabs = ui::row(cx)
            .bg(t.colors.surface)
            .rounded(t.panel_radius)
            .gap(px(2.))
            .p(px(4.))
            .max_w_full()
            .flex_wrap()
            .children(Example::ALL.map(|example| {
                let (icon, key) = example.info();
                let active = self.example == example;
                ui::button(key, tr(cx, key), cx)
                    .ghost()
                    .aria_selected(active)
                    .px(if show_icons { px(12.) } else { px(6.) })
                    .when(show_icons, |s| s.icon(icon))
                    .when(active, |s| {
                        s.bg(t.colors.selected).text_color(t.colors.accent)
                    })
                    .on_click(cx.listener(move |this, _, _, cx| this.select(example, cx)))
            }));
        ui::row(cx)
            .w_full()
            .flex_wrap()
            .justify_between()
            .child(ui::title(tr(cx, "gallery-playground"), cx))
            .child(tabs)
    }

    fn properties(&self, cx: &mut Context<Self>) -> Div {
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

impl Render for Playground {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let width = Layout::new(w.viewport_size().width, t).content;
        let inspector = (t.body * 18.).max(px(274.)) + t.gap;
        let side_by_side = width >= inspector + px(396.);
        let available = if side_by_side {
            width - inspector
        } else {
            width
        };
        let preview = self
            .preview(available, cx)
            .when(side_by_side, |s| s.flex_1())
            .when(!side_by_side, |s| s.w_full());
        let properties = self
            .properties(cx)
            .border_color(t.colors.border)
            .when(side_by_side, |s| {
                s.w(inspector).border_l_1().flex_shrink_0()
            })
            .when(!side_by_side, |s| s.w_full().border_t_1());
        let stage = div()
            .flex()
            .w_full()
            .min_w_0()
            .flex_shrink_0()
            .border_1()
            .border_color(t.colors.border)
            .rounded(t.panel_radius)
            .overflow_hidden()
            .when(!side_by_side, |s| s.flex_col())
            .child(preview)
            .child(properties);
        ui::column(cx)
            .w_full()
            .min_w_0()
            .gap(t.padding + px(4.))
            .child(self.header(width, cx))
            .child(stage)
            .child(appearance::theme(width, cx))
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

fn field_text(field: &Entity<InputState>, fallback: &str, cx: &App) -> SharedString {
    let text = field.read(cx).value();
    if text.trim().is_empty() {
        tr(cx, fallback)
    } else {
        text
    }
}
