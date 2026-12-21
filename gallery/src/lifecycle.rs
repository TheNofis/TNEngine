//! Интеграционная проверка запуска, клавиатуры и повторного чтения профиля.
use super::*;
use gpui::{AnyWindowHandle, AsyncApp, KeyUpEvent, Keystroke, PlatformInput, QuitMode};
use std::{
    cell::{Cell, RefCell},
    process::Command,
    rc::Rc,
};
use tnengine::components::Root;

#[test]
fn keyboard_and_restart() {
    // Только дочерний процесс получает временные XDG. Параллельные тесты
    // не меняют окружение друг друга и не обращаются к профилю галереи.
    const MODE: &str = "TN_GALLERY_TEST_PROFILE";
    let Some(profile) = std::env::var_os(MODE) else {
        let tmp = tempfile::tempdir().unwrap();
        for pass in ["initial", "restart"] {
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "lifecycle::keyboard_and_restart", "--nocapture"])
                .env(MODE, tmp.path())
                .env("TN_GALLERY_TEST_PASS", pass)
                .env("XDG_CONFIG_HOME", tmp.path())
                .env("XDG_DATA_HOME", tmp.path())
                .env("XDG_CACHE_HOME", tmp.path())
                .status()
                .unwrap();
            assert!(status.success(), "{pass}");
        }
        return;
    };
    for key in ["XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME"] {
        assert_eq!(std::env::var_os(key).as_ref(), Some(&profile));
    }
    let restart = std::env::var("TN_GALLERY_TEST_PASS").unwrap() == "restart";
    let mut defaults = Preferences {
        language: Some("en".into()),
        theme: Theme::new().mode(ThemeMode::Dark),
        ..Default::default()
    };
    defaults.theme.animations = false;
    let mut app = Application::new("Gallery test")
        .id("org.example.gallery-test")
        .single_instance()
        .defaults(defaults);
    for (lang, ftl) in LOCALES {
        app = app.locale(lang, ftl);
    }
    let session = app.prepare().unwrap();
    let passed = Rc::new(Cell::new(false));
    let finished = passed.clone();
    tnengine::shell::platform::headless()
        .with_quit_mode(QuitMode::Explicit)
        .with_assets(tnengine::assets::AllAssets)
        .run(move |cx| {
            tnengine::components::init(cx);
            let gallery = Rc::new(RefCell::new(None));
            let holder = gallery.clone();
            let open = cx.open_window(Default::default(), move |w, cx| {
                session.attach(w, cx).unwrap();
                assert_eq!(tokens(cx).dark, !restart);
                assert_eq!(
                    tr(cx, "tn-settings").as_ref(),
                    if restart {
                        "Настройки"
                    } else {
                        "Settings"
                    }
                );
                if restart {
                    assert_eq!(preferences(cx).theme.font_size, 19);
                    assert_eq!(preferences(cx).switches.get("test"), Some(&false));
                }
                let view = cx.new(|cx| Gallery::new(w, cx));
                *holder.borrow_mut() = Some(view.clone());
                cx.new(|cx| Root::new(view, w, cx))
            });
            cx.spawn(async move |cx| {
                let window = AnyWindowHandle::from(open.await.unwrap());
                let page = gallery.take().unwrap();
                draw(window, cx);
                for start in [ui::State::Loading, ui::State::Error] {
                    window
                        .update(cx, |_, w, cx| {
                            page.update(cx, |v, cx| {
                                v.feedback = start;
                                v.open_page(Page::Feedback, w, cx);
                            })
                        })
                        .unwrap();
                    draw(window, cx);
                    for _ in 0..3 {
                        press("tab", window, cx);
                        let picker = window
                            .update(cx, |_, w, cx| {
                                page.read(cx).feedback_focus.iter().any(|f| f.is_focused(w))
                            })
                            .unwrap();
                        if !picker {
                            break;
                        }
                    }
                    press("enter", window, cx);
                    assert!(page.read_with(cx, |v, _| v.feedback == ui::State::Empty
                        && v.page == Page::Feedback));
                    press("enter", window, cx);
                    assert!(page.read_with(cx, |v, _| v.page == Page::Fields));
                }
                if !restart {
                    window
                        .update(cx, |_, w, cx| {
                            for i in 0..500 {
                                update_preferences(w, cx, |p| {
                                    p.switches.insert("test".into(), i % 2 == 0);
                                });
                            }
                            update_preferences(w, cx, |p| {
                                p.language = Some("ru".into());
                                p.theme.mode = ThemeMode::Light;
                                p.theme.font_size = 19;
                            });
                        })
                        .unwrap();
                }
                finished.set(true);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    assert!(passed.get());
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
