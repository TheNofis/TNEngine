//! Клавиатурный выбор в группе и в диалоге подтверждения без доступа к настройкам.
#![cfg(target_os = "linux")]

use gpui::{
    AnyWindowHandle, AppContext, AsyncApp, Context, Entity, FocusHandle, IntoElement, KeyUpEvent,
    Keystroke, ParentElement, PlatformInput, QuitMode, Render, Styled, Window, px,
};
use gpui_component::{Root, Selectable, WindowExt, notification::Notification};
use gpui_kit_assets::IconName;
use std::{cell::Cell, rc::Rc, time::Duration};
use tn_core::{Theme, i18n::Catalog};
use tn_shell::layout;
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

fn check_keys<V: Render + 'static>(
    create: impl FnOnce(&mut Context<V>) -> V + 'static,
    check: impl AsyncFnOnce(Entity<V>, AnyWindowHandle, &mut AsyncApp) + 'static,
) {
    let finished = Rc::new(Cell::new(false));
    let passed = finished.clone();
    gpui_platform::headless()
        .with_quit_mode(QuitMode::Explicit)
        .with_assets(gpui_kit_assets::AllAssets)
        .run(move |cx| {
            gpui_component::init(cx);
            cx.set_global(Translations(Catalog::new(&[]).unwrap()));
            let page = cx.new(create);
            let root = page.clone();
            let open = cx.open_window(Default::default(), move |w, cx| {
                let theme = Theme {
                    animations: false,
                    ..Theme::default()
                };
                ui::theme::apply_theme(theme, w, cx);
                cx.new(|cx| Root::new(root, w, cx))
            });
            cx.spawn(async move |cx| {
                let window = AnyWindowHandle::from(open.await.unwrap());
                draw(window, cx);
                check(page, window, cx).await;
                window.update(cx, |_, w, _| w.remove_window()).unwrap();
                passed.set(true);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    assert!(finished.get());
}

struct Docked {
    items: [FocusHandle; 3],
    opened: Option<usize>,
}

impl Render for Docked {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let items: Vec<_> = self
            .items
            .iter()
            .enumerate()
            .map(|(i, focus)| {
                let selected = self.opened == Some(i);
                layout::nav_icon(
                    ("page", i),
                    IconName::Plus,
                    format!("Page {i}"),
                    selected,
                    cx,
                )
                .track_focus(focus)
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.opened = Some(i);
                    cx.notify();
                }))
            })
            .collect();
        layout::docked("content", layout::dock("dock", "Pages", items, cx), cx)
    }
}

#[test]
fn dock_opens_pages_from_the_keyboard() {
    check_keys(
        |cx| Docked {
            items: std::array::from_fn(|_| cx.focus_handle()),
            opened: Some(0),
        },
        async |page, window, cx| {
            window
                .update(cx, |_, w, cx| {
                    let focus = page.read(cx).items[0].clone();
                    focus.focus(w, cx);
                })
                .unwrap();
            draw(window, cx);
            press("right", window, cx);
            window
                .update(cx, |_, w, cx| {
                    assert!(page.read(cx).items[1].is_focused(w));
                    assert_eq!(page.read(cx).opened, Some(0));
                })
                .unwrap();
            press("enter", window, cx);
            page.read_with(cx, |page, _| assert_eq!(page.opened, Some(1)));
        },
    );
}

#[test]
fn enter_respects_cancel_and_returns_to_the_trigger() {
    check_keys(
        |cx| Page {
            choices: [cx.focus_handle(), cx.focus_handle()],
        },
        async |page, window, cx| {
            let [first, second] = page.read_with(cx, |v, _| v.choices.clone());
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
                })
                .unwrap();
        },
    );
}

struct Pairs {
    narrow: bool,
    selected: Rc<Cell<Option<usize>>>,
}

impl Render for Pairs {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let buttons = [0, 1, 2, 3].map(|i| {
            let selected = self.selected.clone();
            ui::button(("tile", i), format!("T{i}"), cx)
                .min_w(px(70.))
                .on_click(move |_, _, _| selected.set(Some(i)))
        });
        let width = if self.narrow { 174. } else { 400. };
        ui::column(cx)
            .items_start()
            .child(ui::choice_pairs("grid", "Options", buttons, cx).w(px(width)))
    }
}

#[test]
fn vertical_arrows_follow_the_wrapped_layout_after_resize() {
    check_keys(
        |_| Pairs {
            narrow: true,
            selected: Rc::default(),
        },
        async |page, window, cx| {
            let selected = page.read_with(cx, |v, _| v.selected.clone());
            press("tab", window, cx);
            press("down", window, cx);
            assert_eq!(selected.get(), None);
            press("enter", window, cx);
            assert_eq!(selected.get(), Some(2));

            for (narrow, key, expected) in [
                (false, "up", 2),
                (false, "right", 3),
                (true, "up", 1),
                (true, "left", 0),
                (true, "left", 3),
            ] {
                page.update(cx, |page, cx| {
                    page.narrow = narrow;
                    cx.notify();
                });
                draw(window, cx);
                selected.set(None);
                press(key, window, cx);
                assert_eq!(selected.get(), None);
                press("enter", window, cx);
                assert_eq!(selected.get(), Some(expected), "narrow={narrow}, key={key}");
            }
        },
    );
}
