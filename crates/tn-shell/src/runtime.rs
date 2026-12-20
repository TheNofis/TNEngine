use gpui::{App, Global};
use tn_core::{AppInfo, AppPaths, Preferences, SettingsStore};

/// Глобальное состояние программы. Изменения настроек проходят через оболочку.
pub struct Session {
    /// Метаданные программы.
    pub info: AppInfo,
    /// Каталоги приложения.
    pub paths: AppPaths,
    pub(crate) defaults: Preferences,
    pub(crate) preferences: Preferences,
    pub(crate) store: Option<SettingsStore>,
    pub(crate) notice: Option<&'static str>,
}

impl Global for Session {}

impl Session {
    pub(crate) fn load(info: AppInfo, paths: AppPaths, mut defaults: Preferences) -> Self {
        defaults.normalize();
        let store = SettingsStore::new(&paths.config);
        let (preferences, store, notice) = match store.load(&defaults) {
            Ok(loaded) => (
                loaded.preferences,
                Some(store),
                loaded.recovered.map(|path| {
                    log::warn!("Settings backup: {}", path.display());
                    "tn-recovered"
                }),
            ),
            Err(err) => {
                log::warn!("Cannot load {}: {err}", store.path().display());
                (defaults.clone(), None, Some("tn-read-only"))
            }
        };
        Self {
            info,
            paths,
            defaults,
            preferences,
            store,
            notice,
        }
    }

    /// Начальные настройки с учётом выбранной приложением палитры.
    pub fn defaults(&self) -> &Preferences {
        &self.defaults
    }

    /// Возможно ли сохранение текущего формата.
    pub fn can_save(&self) -> bool {
        self.store.is_some()
    }
}

/// Сохранённые предпочтения пользователя или начальные значения программы.
pub fn preferences(cx: &App) -> &Preferences {
    &cx.global::<Session>().preferences
}
