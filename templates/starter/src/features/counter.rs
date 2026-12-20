use crate::domain::Count;
use tnengine::prelude::*;

#[derive(Default)]
pub struct Counter(Count);

impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let step = if preferences(cx).switches.get("counter.step") == Some(&true) {
            5
        } else {
            1
        };
        let mut args = FluentArgs::new();
        args.set("count", self.0.value());
        layout::page(cx)
            .items_center()
            .justify_center()
            .gap(tokens(cx).padding)
            .child(ui::title(tr_args(cx, "app-total", &args), cx))
            .child(
                ui::row(cx)
                    .child(
                        ui::button("increment", format!("+{step}"), cx)
                            .primary()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.0.increment(step);
                                cx.notify();
                            })),
                    )
                    .child(
                        ui::button("clear", tr(cx, "app-clear"), cx)
                            .disabled(self.0.value() == 0)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.0 = Count::default();
                                cx.notify();
                            })),
                    ),
            )
    }
}
