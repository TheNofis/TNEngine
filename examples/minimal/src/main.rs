//! Одно окно с выбором темы без дополнительных зависимостей.
use tnengine::{gpui, prelude::*};

struct Minimal;

impl Render for Minimal {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // В этом окне у обеих строк короткие подписи. Место под варианты
        // уменьшается вместе с шириной окна даже при шрифте 20 px.
        let body = ui::column(cx)
            .mx_auto()
            .w_full()
            .max_w(px(720.))
            .p(tokens(cx).padding)
            .gap_0()
            .child(
                ui::title(tr(cx, "tn-appearance"), cx)
                    .id("appearance")
                    .role(gpui::Role::Heading)
                    .aria_level(1)
                    .aria_label(tr(cx, "tn-appearance")),
            )
            .child(settings::mode_picker(cx).flex_nowrap())
            .child(settings::language_picker(cx).flex_nowrap());
        layout::page(cx).child(body)
    }
}

fn main() -> gpui::Result<()> {
    Application::new("TN Minimal")
        .id("com.thenofis.tn-minimal")
        .size(560., 280.)
        .min_size(480., 240.)
        .run(|_, _| Minimal)
}
