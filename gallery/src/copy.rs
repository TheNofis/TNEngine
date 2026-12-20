//! Одно подтверждение на окно. Повторное нажатие сразу заменяет содержимое буфера.
use std::time::Duration;
use tnengine::{
    components::{Colorize, live_region::LiveRegion},
    gpui::{ClickEvent, ClipboardItem, Hsla, SharedString, Task},
    prelude::*,
};

/// Цвет входит в ключ, чтобы после смены темы не отмечать новое значение.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Source {
    Color(&'static str, Hsla),
    Palette(Hsla, Hsla),
    Cover(Hsla),
}

impl Source {
    fn message(self, cx: &App) -> SharedString {
        match self {
            Self::Color(_, value) => {
                format!("{} · {}", tr(cx, "gallery-copied"), value.to_hex()).into()
            }
            Self::Palette(..) => tr(cx, "gallery-palette-copied"),
            Self::Cover(_) => tr(cx, "gallery-copied-svg"),
        }
    }
}

#[derive(Clone)]
pub(super) struct Copies(Entity<Option<(Source, Task<()>)>>);

impl Copies {
    pub(super) fn new(cx: &mut App) -> Self {
        Self(cx.new(|_| None))
    }

    pub(super) fn observe<T: 'static>(&self, cx: &mut Context<T>) {
        cx.observe(&self.0, |_, _, cx| cx.notify()).detach();
    }

    pub(super) fn active(&self, source: Source, cx: &App) -> bool {
        self.0
            .read(cx)
            .as_ref()
            .is_some_and(|(key, _)| *key == source)
    }

    pub(super) fn color_icon(&self, source: Source, cx: &App) -> Icon {
        let t = tokens(cx);
        let (icon, color) = if self.active(source, cx) {
            (IconName::Check, t.colors.success)
        } else {
            (IconName::Copy, t.colors.muted)
        };
        Icon::new(icon).size(t.body).text_color(color)
    }

    pub(super) fn announcement(&self, cx: &App) -> LiveRegion {
        let text = self.0.read(cx).as_ref().map(|(key, _)| key.message(cx));
        LiveRegion::new("copy-status", text.unwrap_or_default())
            .absolute()
            .size_0()
            .overflow_hidden()
    }

    pub(super) fn handler<F: Fn(&App) -> String + 'static>(
        &self,
        source: Source,
        value: F,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static + use<F> {
        let state = self.0.clone();
        move |_, _, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(value(cx)));
            state.update(cx, |last, cx| {
                // Замена задачи отменяет старый таймер, в том числе при повторном нажатии.
                let timer = cx.spawn(async move |owner, cx| {
                    cx.background_executor().timer(Duration::from_secs(2)).await;
                    let _ = owner.update(cx, |last, cx| {
                        *last = None;
                        cx.notify();
                    });
                });
                *last = Some((source, timer));
                cx.notify();
            });
        }
    }
}
