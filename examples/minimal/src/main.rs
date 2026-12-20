//! Одно окно с выбором темы без дополнительных зависимостей.
use tnengine::{gpui, prelude::*};

struct Minimal;

impl Render for Minimal {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        layout::page(cx)
            .p(tokens(cx).padding)
            .child(ui::title(tr(cx, "tn-appearance"), cx))
            .child(settings::mode_picker(cx))
            .child(settings::language_picker(cx))
    }
}

fn main() -> gpui::Result<()> {
    Application::new("TN Minimal")
        .id("com.thenofis.tn-minimal")
        .size(560., 280.)
        .min_size(480., 240.)
        .run(|_, _| Minimal)
}
