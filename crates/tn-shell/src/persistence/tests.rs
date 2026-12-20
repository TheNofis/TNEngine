use super::*;
use crate::{preferences, settings, update_preferences};
use gpui::{AsyncApp, Context, IntoElement, QuitMode, Render, WindowHandle};
use gpui_component::Root;
use smol::Timer;
use std::{cell::Cell, fs, path::Path, rc::Rc, sync::mpsc, time::Duration};
use tn_core::{AppInfo, AppPaths, Theme, i18n::Catalog};
use tn_ui::Translations;

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
    }
}

fn run(path: &Path, test: impl AsyncFnOnce(WindowHandle<Root>, &mut AsyncApp) + 'static) {
    let paths = AppPaths {
        config: path.into(),
        data: path.join("data"),
        logs: path.join("logs"),
        cache: path.join("cache"),
    };
    let finished = Rc::new(Cell::new(false));
    let passed = finished.clone();
    gpui_platform::headless()
        .with_quit_mode(QuitMode::Explicit)
        .with_assets(gpui_kit_assets::AllAssets)
        .run(move |cx| {
            gpui_component::init(cx);
            cx.set_global(Translations(Catalog::new(&[]).unwrap()));
            cx.set_global(Session::load(
                AppInfo::new("Test"),
                paths,
                Preferences::default(),
            ));
            let window = cx.open_window(Default::default(), |w, cx| {
                tn_ui::theme::apply_theme(Theme::default(), w, cx);
                let view = cx.new(|_| Page);
                cx.new(|cx| Root::new(view, w, cx))
            });
            cx.spawn(async move |cx| {
                let window = window.await.unwrap();
                let ok = smol::future::or(
                    async {
                        test(window, cx).await;
                        true
                    },
                    async {
                        Timer::after(Duration::from_secs(5)).await;
                        false
                    },
                )
                .await;
                passed.set(ok);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    assert!(finished.get());
}

async fn wait_for(state: SaveState, cx: &AsyncApp) {
    while cx.update(|cx| cx.global::<Session>().save_state()) != state {
        Timer::after(Duration::from_millis(2)).await;
    }
}

#[test]
fn writes_are_serial_and_quitting_flushes_the_latest_change() {
    let tmp = tempfile::tempdir().unwrap();
    let store = SettingsStore::new(tmp.path());
    let (observed, changes) = mpsc::channel();
    run(tmp.path(), async move |window, cx| {
        let (ready, active) = channel::bounded(1);
        let (release, wait) = mpsc::channel();
        window
            .update(cx, |_, w, cx| {
                let mut first = true;
                let writer = Writer::new(
                    move |prefs| {
                        observed.send(prefs.theme.font_size).unwrap();
                        if first {
                            first = false;
                            ready.try_send(()).unwrap();
                            wait.recv_timeout(Duration::from_secs(2)).unwrap();
                        }
                        store.save(prefs)
                    },
                    w.window_handle(),
                    cx,
                );
                cx.global_mut::<Session>().writer = Some(writer);
                update_preferences(w, cx, |p| p.theme.font_size = 12);
            })
            .unwrap();
        active.recv().await.unwrap();
        window
            .update(cx, |_, w, cx| {
                for size in 13..=20 {
                    update_preferences(w, cx, |p| {
                        p.language = Some("ru".into());
                        p.theme.font_size = size;
                    });
                }
                assert_eq!(preferences(cx).theme.font_size, 20);
                assert_eq!(tr(cx, "tn-settings").as_ref(), "Настройки");
                assert_eq!(cx.global::<Session>().save_state(), SaveState::Pending);
            })
            .unwrap();
        release.send(()).unwrap();
        // Сразу закрыть приложение, не дожидаясь обратного вызова записи.
    });
    let saved = SettingsStore::new(tmp.path())
        .load(&Preferences::default())
        .unwrap();
    assert_eq!(saved.preferences.theme.font_size, 20);
    assert_eq!(saved.preferences.language.as_deref(), Some("ru"));
    assert_eq!(changes.try_iter().collect::<Vec<_>>(), [12, 20]);
}

#[test]
fn can_retry_the_same_values_but_never_overwrite_an_unknown_schema() {
    let tmp = tempfile::tempdir().unwrap();
    let store = SettingsStore::new(tmp.path());
    run(tmp.path(), async move |window, cx| {
        fs::create_dir(store.path()).unwrap();
        window
            .update(cx, |_, w, cx| {
                update_preferences(w, cx, |p| p.language = Some("ru".into()));
            })
            .unwrap();
        wait_for(SaveState::Failed, cx).await;
        fs::remove_dir(store.path()).unwrap();
        window
            .update(cx, |_, w, cx| settings::retry_save(w, cx))
            .unwrap();
        wait_for(SaveState::Saved, cx).await;
        let saved = store.load(&Preferences::default()).unwrap();
        assert_eq!(saved.preferences.language.as_deref(), Some("ru"));

        let future = br#"{"version":123,"new":true}"#;
        fs::write(store.path(), future).unwrap();
        window
            .update(cx, |_, w, cx| {
                update_preferences(w, cx, |p| p.language = None);
            })
            .unwrap();
        wait_for(SaveState::ReadOnly, cx).await;
        window
            .update(cx, |_, w, cx| {
                assert!(!cx.global::<Session>().can_save());
                settings::retry_save(w, cx);
                assert_eq!(cx.global::<Session>().save_state(), SaveState::ReadOnly);
            })
            .unwrap();
        assert_eq!(fs::read(store.path()).unwrap(), future);
    });
}
