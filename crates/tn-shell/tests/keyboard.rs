//! Клавиатурный выбор в группе и в диалоге подтверждения без доступа к настройкам.
#![cfg(target_os = "linux")]

use gpui::{
    AnyWindowHandle, AppContext, AsyncApp, Context, FocusHandle, IntoElement, KeyUpEvent,
    Keystroke, PlatformInput, QuitMode, Render, Window,
};
use gpui_component::{Root, Selectable, WindowExt, notification::Notification};
use std::{cell::Cell, rc::Rc, time::Duration};
use tn_core::{Theme, i18n::Catalog};
use tn_ui::{self as ui, Translations};

struct Page {
    choices: [FocusHandle; 2],
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = self.choices.iter().enumerate().map(|(i, focus)| {
            ui::button(("option", i), format!("Option {i}"), cx)
                .track_focus(focus)
                .selected(i == 0)
        });
        ui::choice_group("options", "Options", buttons, cx)
    }
}

fn draw(window: AnyWindowHandle, cx: &mut AsyncApp) {
    window.update(cx, |_, w, cx| w.draw(cx).clear(cx)).unwrap();
}

fn press(key: &'static str, window: AnyWindowHandle, cx: &mut AsyncApp) {
    window
        .update(cx, |_, w, cx| {
            let keystroke = Keystroke::parse(key).unwrap();
            w.dispatch_keystroke(keystroke.clone(), cx);
            w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
        })
        .unwrap();
    draw(window, cx);
}

#[test]
fn enter_respects_cancel_and_returns_to_the_trigger() {
    let finished = Rc::new(Cell::new(false));
    let passed = finished.clone();
    gpui_platform::headless()
        .with_quit_mode(QuitMode::Explicit)
        .with_assets(gpui_kit_assets::AllAssets)
        .run(move |cx| {
            gpui_component::init(cx);
            cx.set_global(Translations(Catalog::new(&[]).unwrap()));
            let first = cx.focus_handle();
            let second = cx.focus_handle();
            let choices = [first.clone(), second.clone()];
            let open = cx.open_window(Default::default(), move |w, cx| {
                let theme = Theme {
                    animations: false,
                    ..Theme::default()
                };
                ui::theme::apply_theme(theme, w, cx);
                let page = cx.new(|_| Page { choices });
                cx.new(|cx| Root::new(page, w, cx))
            });
            cx.spawn(async move |cx| {
                let window = AnyWindowHandle::from(open.await.unwrap());
                draw(window, cx);
                window.update(cx, |_, w, cx| first.focus(w, cx)).unwrap();
                press("left", window, cx);
                let warning = window
                    .update(cx, |_, w, cx| {
                        w.push_notification(Notification::warning("Read only").autohide(false), cx);
                        let warning = w.notifications(cx)[0].entity_id();
                        ui::notify("Added", w, cx);
                        ui::notify("Saved", w, cx);
                        assert_eq!(w.notifications(cx).len(), 2);
                        warning
                    })
                    .unwrap();
                let accepted = Rc::new(Cell::new(0));
                for (keys, total) in [
                    (&["enter"][..], 0),
                    (&["tab", "escape"], 0),
                    (&["tab", "tab", "enter"], 0),
                    (&["space"], 0),
                    (&["tab", "enter"], 1),
                    (&["tab", "space"], 2),
                ] {
                    let calls = accepted.clone();
                    window
                        .update(cx, |_, w, cx| {
                            assert!(second.is_focused(w));
                            ui::confirm("Delete?", w, cx, move |_, _| calls.set(calls.get() + 1));
                        })
                        .unwrap();
                    draw(window, cx);
                    draw(window, cx);
                    for key in keys {
                        press(key, window, cx);
                    }
                    window
                        .update(cx, |_, w, cx| {
                            assert!(!w.has_active_dialog(cx), "{keys:?}");
                            assert!(second.is_focused(w), "{keys:?}");
                        })
                        .unwrap();
                    assert_eq!(accepted.get(), total, "{keys:?}");
                }
                // GPUI убирает уведомление из списка после завершения перехода.
                for _ in 0..50 {
                    if window
                        .update(cx, |_, w, cx| w.notifications(cx).len())
                        .unwrap()
                        == 1
                    {
                        break;
                    }
                    cx.background_executor()
                        .timer(Duration::from_millis(20))
                        .await;
                }
                press("right", window, cx);
                window
                    .update(cx, |_, w, cx| {
                        assert!(first.is_focused(w));
                        let remaining = w.notifications(cx);
                        assert_eq!(remaining.len(), 1);
                        assert_eq!(remaining[0].entity_id(), warning);
                        w.remove_window();
                    })
                    .unwrap();
                passed.set(true);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    assert!(finished.get());
}
