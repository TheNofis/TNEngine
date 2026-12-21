//! Подключение TNEngine к приложению, которое само запускает GPUI и создаёт Root.
use std::{cell::RefCell, rc::Rc};
use tnengine::{
    assets::AllAssets,
    components::{self, Root},
    gpui,
    prelude::*,
    shell::platform,
};

struct Host {
    ready: bool,
}

impl Render for Host {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.ready {
            return div();
        }
        layout::page(cx)
            .p(tokens(cx).padding)
            .child(settings::mode_picker(cx))
            .child(settings::language_picker(cx))
    }
}

fn main() -> gpui::Result<()> {
    let session = Application::new("Embedded")
        .id("com.thenofis.embedded")
        .prepare()?;
    let error = Rc::new(RefCell::new(None));
    let result = error.clone();
    platform::application()
        .with_assets(AllAssets)
        .run(move |cx| {
            components::init(cx);
            let failure = error.clone();
            let open = cx.open_window(Default::default(), move |w, cx| {
                if let Err(err) = session.attach(w, cx) {
                    *failure.borrow_mut() = Some(err);
                    cx.quit();
                }
                let host = cx.new(|_| Host {
                    ready: failure.borrow().is_none(),
                });
                cx.new(|cx| Root::new(host, w, cx))
            });
            cx.spawn(async move |cx| {
                if let Err(err) = open.await {
                    *error.borrow_mut() = Some(err);
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();
            cx.activate(true);
        });
    let outcome = result.take();
    outcome.map_or(Ok(()), Err)
}
