//! Последовательное сохранение предпочтений. Начатую запись нельзя отменять
//! при следующем изменении, поскольку старый файл мог бы заменить новый.
use crate::{SaveState, Session};
use gpui::{AnyWindowHandle, App, AppContext, Window};
use smol::channel::{self, Sender};
use std::io;
use tn_core::{Preferences, SettingsStore};
use tn_ui::{notify, tr};

struct Snapshot {
    revision: u64,
    preferences: Preferences,
}

pub(crate) struct Writer {
    sender: Sender<Snapshot>,
    revision: u64,
    window: AnyWindowHandle,
}

impl Writer {
    fn new(
        mut write: impl FnMut(&Preferences) -> io::Result<()> + Send + 'static,
        window: AnyWindowHandle,
        cx: &mut App,
    ) -> Self {
        let (sender, queue) = channel::bounded::<Snapshot>(1);
        let (completed, results) = channel::bounded(1);
        let mut task = Some(cx.background_spawn(async move {
            while let Ok(snapshot) = queue.recv().await {
                let (next, result) = smol::unblock(move || {
                    let result = write(&snapshot.preferences);
                    (write, result)
                })
                .await;
                write = next;
                let state = match result {
                    Ok(()) => SaveState::Saved,
                    Err(error) => {
                        log::warn!("Failed to save settings: {error}");
                        if error.kind() == io::ErrorKind::Unsupported {
                            SaveState::ReadOnly
                        } else {
                            SaveState::Failed
                        }
                    }
                };
                let _ = completed.force_send((snapshot.revision, state));
                if state == SaveState::ReadOnly {
                    break;
                }
            }
        }));
        // Закрытие канала оставляет приёмнику последний снимок. Время завершения
        // ограничено штатным тайм-аутом GPUI для on_app_quit.
        let shutdown = sender.clone();
        cx.on_app_quit(move |_| {
            shutdown.close();
            let pending = task.take();
            async move {
                if let Some(task) = pending {
                    task.await;
                }
            }
        })
        .detach();
        cx.spawn(async move |cx| {
            while let Ok((revision, state)) = results.recv().await {
                cx.update(|cx| complete(revision, state, cx));
            }
        })
        .detach();
        Self {
            sender,
            revision: 0,
            window,
        }
    }
}

pub(crate) fn save(window: &mut Window, cx: &mut App) {
    let session = cx.global::<Session>();
    if !session.can_save() {
        notify(tr(cx, "tn-read-only"), window, cx);
        return;
    }
    let handle = window.window_handle();
    if session.writer.is_none() {
        let store = SettingsStore::new(&session.paths.config);
        let writer = Writer::new(move |prefs| store.save(prefs), handle, cx);
        cx.global_mut::<Session>().writer = Some(writer);
    }
    let session = cx.global_mut::<Session>();
    let writer = session.writer.as_mut().unwrap();
    writer.window = handle;
    writer.revision += 1;
    session.save_state = SaveState::Pending;
    session.notice = None;
    let snapshot = Snapshot {
        revision: writer.revision,
        preferences: session.preferences.clone(),
    };
    if writer.sender.force_send(snapshot).is_err() {
        session.save_state = SaveState::ReadOnly;
        session.notice = Some("tn-read-only");
    }
}

fn complete(revision: u64, state: SaveState, cx: &mut App) {
    let Some(writer) = &cx.global::<Session>().writer else {
        return;
    };
    if state != SaveState::ReadOnly && writer.revision != revision {
        return;
    }
    let handle = writer.window;
    let session = cx.global_mut::<Session>();
    session.save_state = state;
    session.notice = match state {
        SaveState::ReadOnly => Some("tn-read-only"),
        SaveState::Failed => Some("tn-save-failed"),
        _ => None,
    };
    if let Some(key) = session.notice {
        let _ = cx.update_window(handle, |_, window, cx| notify(tr(cx, key), window, cx));
    }
    cx.refresh_windows();
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
