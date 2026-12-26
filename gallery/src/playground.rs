//! У каждого примера свои поля. Переключение образца не пересоздаёт их.
mod cover;
mod inspector;
mod preview;

use super::{Layout, copy::Copies};
use tnengine::{
    components::slider::{SliderEvent, SliderState},
    gpui::{FocusHandle, Point, SharedString},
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
    narrow: bool,
    title: Entity<InputState>,
    height: Entity<SliderState>,
    show_size: bool,
    copy_icon: bool,
    cover: cover::Cover,
    /// Место указателя над сценой, от −1 до 1 по каждой оси.
    gaze: Point<f32>,
    label: Entity<InputState>,
    button: ButtonOptions,
    progress: Entity<SliderState>,
    circle: bool,
    percent: bool,
}

const HEIGHT: f32 = 188.;
const PROGRESS: f32 = 65.;

impl Playground {
    pub(super) fn new(copies: Copies, w: &mut Window, cx: &mut Context<Self>) -> Self {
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
            narrow: false,
            title,
            height,
            show_size: true,
            copy_icon: true,
            cover: cover::Cover::new(),
            gaze: Point::default(),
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

    pub(super) fn tabs(&self, layout: Layout, cx: &mut Context<Self>) -> ui::Toolbar {
        let t = tokens(cx);
        let buttons = Example::ALL.map(|example| {
            let (_, key) = example.info();
            ui::button(key, tr(cx, key), cx)
                .track_focus(&self.example_focus[example as usize])
                .selected(self.example == example)
                .when(layout.short_header, |s| s.px(t.gap).flex_grow(1.))
                .on_click(cx.listener(move |this, _, _, cx| this.select(example, cx)))
        });
        let tabs = ui::choice_group("examples", tr(cx, "gallery-samples"), buttons, cx);
        ui::raise(tabs, cx).when(layout.short_header, |s| s.w_full())
    }
}

impl Render for Playground {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let window = w.viewport_size();
        let layout = Layout::new(window.width, tokens(cx));
        let side = layout.inspector;
        let width = layout.content - side.map_or(px(0.), |width| width + Layout::GUTTER);
        let stage = side.map(|_| Layout::stage(window.height, cx));
        let preview = self.preview(width, stage, w, cx);
        let properties = self.properties(preview::can_narrow(width), cx);
        div()
            .flex()
            .w_full()
            .min_w_0()
            .gap(Layout::GUTTER)
            .when(side.is_none(), |s| s.flex_col())
            .child(preview.when(side.is_some(), |s| s.flex_1()))
            .child(match side {
                Some(width) => properties.w(width).flex_shrink_0().self_start(),
                None => properties.w_full(),
            })
    }
}

fn field_text(field: &Entity<InputState>, fallback: &str, cx: &App) -> SharedString {
    let text = field.read(cx).value();
    if text.trim().is_empty() {
        tr(cx, fallback)
    } else {
        text
    }
}
