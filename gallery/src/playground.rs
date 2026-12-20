//! У каждого примера свои поля. Переключение образца не пересоздаёт их.
mod inspector;
mod preview;

use super::{Layout, appearance, copy::Copies};
use std::sync::Arc;
use tnengine::{
    components::slider::{SliderEvent, SliderState},
    gpui::{Div, FocusHandle, Image, ScrollAnchor, ScrollHandle, SharedString},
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

#[derive(Default, PartialEq, Eq)]
struct ButtonOptions {
    style: Style,
    hide_icon: bool,
    disabled: bool,
    clicks: u32,
}

pub(super) struct Playground {
    copies: Copies,
    example: Example,
    example_focus: [FocusHandle; Example::ALL.len()],
    scroll: ScrollHandle,
    inspector_anchor: ScrollAnchor,
    to_inspector: FocusHandle,
    to_preview: FocusHandle,
    narrow: bool,
    grid: bool,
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

const HEIGHT: f32 = 172.;
const PROGRESS: f32 = 65.;

impl Playground {
    pub(super) fn new(
        scroll: ScrollHandle,
        copies: Copies,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        copies.observe(cx);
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
        Self {
            copies,
            example: Example::Card,
            example_focus: Example::ALL.map(|_| cx.focus_handle()),
            inspector_anchor: ScrollAnchor::for_handle(scroll.clone()),
            scroll,
            to_inspector: cx.focus_handle(),
            to_preview: cx.focus_handle(),
            narrow: false,
            grid: true,
            title,
            height,
            show_size: true,
            copy_icon: true,
            cover: preview::cover(),
            label,
            button: ButtonOptions::default(),
            progress,
            circle: false,
            percent: true,
        }
    }

    pub(super) fn example(&self) -> Example {
        self.example
    }

    pub(super) fn selected_focus(&self) -> FocusHandle {
        self.example_focus[self.example as usize].clone()
    }

    pub(super) fn select(&mut self, example: Example, cx: &mut Context<Self>) {
        self.example = example;
        cx.notify();
    }

    pub(super) fn show_variant(&mut self, key: &str, cx: &mut Context<Self>) {
        match key {
            "gallery-filled" => self.button.style = Style::Filled,
            "gallery-outline" => self.button.style = Style::Outline,
            "gallery-ghost" => self.button.style = Style::Ghost,
            "gallery-line" => self.circle = false,
            "gallery-circle" => self.circle = true,
            _ => return,
        }
        cx.notify();
    }

    fn modified(&self, cx: &App) -> bool {
        match self.example {
            Example::Card => {
                !self.title.read(cx).value().is_empty()
                    || self.height.read(cx).value().start() != HEIGHT
                    || !self.show_size
                    || !self.copy_icon
            }
            Example::Button => {
                !self.label.read(cx).value().is_empty() || self.button != ButtonOptions::default()
            }
            Example::Progress => {
                self.progress.read(cx).value().start() != PROGRESS || self.circle || !self.percent
            }
        }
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

    fn header(&self, layout: Layout, cx: &mut Context<Self>) -> Div {
        let t = tokens(cx);
        let show_icons = layout.content >= t.body * 29.;
        let buttons = Example::ALL.map(|example| {
            let (icon, key) = example.info();
            ui::button(key, tr(cx, key), cx)
                .track_focus(&self.example_focus[example as usize])
                .selected(self.example == example)
                .px(if show_icons { t.padding } else { px(3.) })
                .when(layout.short_header, |s| s.flex_grow(1.))
                .when(show_icons, |s| s.icon(icon))
                .on_click(cx.listener(move |this, _, _, cx| this.select(example, cx)))
        });
        let tabs = ui::choice_group("examples", tr(cx, "gallery-samples"), buttons, cx)
            .when(layout.short_header, |s| s.w_full());
        ui::row(cx)
            .w_full()
            .flex_wrap()
            .justify_between()
            .when(!layout.short_header, |s| {
                s.child(ui::title(tr(cx, "gallery-playground"), cx))
            })
            .child(tabs)
    }
}

impl Render for Playground {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = tokens(cx);
        let layout = Layout::new(w.viewport_size().width, t);
        let width = layout.content;
        let side_by_side = layout.inspector.is_some();
        let available = width - layout.inspector.unwrap_or_default() - px(2.);
        let preview = self
            .preview(available, side_by_side, cx)
            .when(side_by_side, |s| s.flex_1())
            .when(!side_by_side, |s| s.w_full());
        let properties = self
            .properties(side_by_side, cx)
            .border_color(t.colors.border)
            .when_some(layout.inspector, |s, inspector| {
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
            .child(
                properties
                    .id("inspector")
                    .anchor_scroll(Some(self.inspector_anchor.clone())),
            );
        ui::column(cx)
            .w_full()
            .min_w_0()
            .gap(t.padding + px(4.))
            .child(self.header(layout, cx))
            .child(stage)
            .child(appearance::theme(width, &self.copies, w, cx))
    }
}

fn stage_header(cx: &App) -> Div {
    let t = tokens(cx);
    ui::row(cx)
        .h(t.control + t.gap * 2.)
        .px(t.padding)
        .flex_shrink_0()
        .justify_between()
        .bg(t.colors.surface)
        .border_b_1()
        .border_color(t.colors.border)
}

fn field_text(field: &Entity<InputState>, fallback: &str, cx: &App) -> SharedString {
    let text = field.read(cx).value();
    if text.trim().is_empty() {
        tr(cx, fallback)
    } else {
        text
    }
}
