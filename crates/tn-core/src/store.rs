use crate::Preferences;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};
use tempfile::NamedTempFile;

const VERSION: u64 = 1;

#[derive(Deserialize, Serialize)]
struct Document {
    version: u64,
    preferences: Preferences,
}

/// Сохранение JSON через временный файл в том же каталоге.
pub fn write_json(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(dir)?;
    let mut tmp = NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut tmp, value)?;
    tmp.write_all(b"\n")?;
    tmp.as_file().sync_all()?;
    tmp.persist(path).map_err(|e| e.error)?;
    Ok(())
}

/// Результат чтения. Повреждённые данные сохраняются отдельно.
#[derive(Debug)]
pub struct Load {
    /// Значения после проверки и миграции.
    pub preferences: Preferences,
    /// Путь к повреждённому файлу, если он найден.
    pub recovered: Option<PathBuf>,
}

/// Версионированное хранилище общих настроек.
#[derive(Debug)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    /// Использует отдельный файл в каталоге конфигурации приложения.
    pub fn new(config_dir: impl AsRef<Path>) -> Self {
        Self {
            path: config_dir.as_ref().join("tn-settings.json"),
        }
    }

    /// Путь к файлу настроек.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Читает настройки или возвращает начальные значения при первом запуске.
    /// При неизвестной версии вызывающий код должен отключить сохранение.
    pub fn load(&self, defaults: &Preferences) -> io::Result<Load> {
        let mut preferences = defaults.clone();
        let mut recovered = None;
        match fs::read(&self.path) {
            Ok(bytes) => match decode(&bytes)? {
                Some(prefs) => preferences = prefs,
                None => {
                    let mut backup = tempfile::Builder::new()
                        .prefix("tn-settings-broken-")
                        .suffix(".json")
                        .tempfile_in(self.path.parent().unwrap())?;
                    backup.write_all(&bytes)?;
                    backup.as_file().sync_all()?;
                    recovered = Some(backup.into_temp_path().keep().map_err(|e| e.error)?);
                    self.write(&preferences)?;
                }
            },
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        preferences.normalize();
        Ok(Load {
            preferences,
            recovered,
        })
    }

    /// Проверяет формат назначения и атомарно заменяет документ.
    /// Повреждённые или более новые документы остаются без изменений.
    pub fn save(&self, prefs: &Preferences) -> io::Result<()> {
        match fs::read(&self.path) {
            Ok(bytes) => {
                if decode(&bytes)?.is_none() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "settings document damaged after startup",
                    ));
                }
            }
            Err(err) if err.kind() == io::ErrorKind::NotFound => {}
            Err(err) => return Err(err),
        }
        self.write(prefs)
    }

    fn write(&self, prefs: &Preferences) -> io::Result<()> {
        let mut preferences = prefs.clone();
        preferences.normalize();
        write_json(
            &self.path,
            &Document {
                version: VERSION,
                preferences,
            },
        )
    }
}

/// Сначала проверяем только номер, чтобы не принять новую схему за повреждение.
fn decode(bytes: &[u8]) -> io::Result<Option<Preferences>> {
    #[derive(Deserialize)]
    struct Header {
        version: u64,
    }
    let Ok(header) = serde_json::from_slice::<Header>(bytes) else {
        return Ok(None);
    };
    match header.version {
        VERSION => Ok(serde_json::from_slice::<Document>(bytes)
            .ok()
            .map(|d| d.preferences)),
        0 => Ok(serde_json::from_slice::<Preferences>(bytes).ok()),
        version => Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("unsupported settings version {version}"),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Accent, Theme};

    #[test]
    fn first_run_roundtrip_and_isolation() {
        let tmp = tempfile::tempdir().unwrap();
        let a = SettingsStore::new(tmp.path().join("a"));
        let b = SettingsStore::new(tmp.path().join("b"));
        let mut prefs = Preferences::default();
        prefs.theme.accent = Accent::Amber;
        assert_eq!(a.load(&prefs).unwrap().preferences, prefs);
        assert!(!a.path().exists());
        a.save(&prefs).unwrap();
        prefs.language = Some("ru".into());
        prefs.switches.insert("demo".into(), true);
        a.save(&prefs).unwrap();
        assert_eq!(a.load(&Preferences::default()).unwrap().preferences, prefs);
        assert_eq!(
            b.load(&Preferences::default()).unwrap().preferences,
            Preferences::default()
        );
        assert_eq!(fs::read_dir(a.path().parent().unwrap()).unwrap().count(), 1);
    }

    #[test]
    fn keeps_broken_data_and_restores_defaults_once() {
        let tmp = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(tmp.path());
        fs::write(store.path(), [0xffu8, 1]).unwrap();
        let prefs = Preferences {
            theme: Theme::new().accent(Accent::Green),
            ..Default::default()
        };
        let result = store.load(&prefs).unwrap();
        assert_eq!(fs::read(result.recovered.unwrap()).unwrap(), [0xff, 1]);
        assert_eq!(result.preferences, prefs);
        assert!(store.load(&prefs).unwrap().recovered.is_none());
    }

    #[test]
    fn save_preserves_damage_before_and_after_loading() {
        let tmp = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(tmp.path());
        let prefs = Preferences::default();
        for bytes in [b"broken".as_slice(), br#"{"version":1,"preferences":"#] {
            fs::write(store.path(), bytes).unwrap();
            assert_eq!(
                store.save(&prefs).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
            assert_eq!(fs::read(store.path()).unwrap(), bytes);
            let recovered = store.load(&prefs).unwrap().recovered.unwrap();
            assert_eq!(fs::read(recovered).unwrap(), bytes);
        }
    }

    #[test]
    fn older_flat_settings_are_upgraded_on_save() {
        let tmp = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(tmp.path());
        fs::write(
            store.path(),
            r#"{"version":0,"language":"ru","theme":{"font_size":99}}"#,
        )
        .unwrap();
        let prefs = store.load(&Preferences::default()).unwrap().preferences;
        assert_eq!(prefs.language.as_deref(), Some("ru"));
        assert_eq!(prefs.theme.font_size, 20);
        store.save(&prefs).unwrap();
        let current: Document = serde_json::from_slice(&fs::read(store.path()).unwrap()).unwrap();
        assert_eq!(current.version, VERSION);
        assert_eq!(current.preferences, prefs);
    }

    #[test]
    fn never_replaces_newer_schema() {
        let tmp = tempfile::tempdir().unwrap();
        let store = SettingsStore::new(tmp.path());
        let future = r#"{"version":2,"future":[7]}"#;
        fs::write(store.path(), future).unwrap();
        assert_eq!(
            store.load(&Preferences::default()).unwrap_err().kind(),
            io::ErrorKind::Unsupported
        );
        assert!(store.save(&Preferences::default()).is_err());
        assert_eq!(fs::read_to_string(store.path()).unwrap(), future);
    }
}
