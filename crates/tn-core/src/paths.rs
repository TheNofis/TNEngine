use std::{io, path::PathBuf};

/// Имя для пользователя, стабильный идентификатор и версия программы.
#[derive(Clone, Debug)]
pub struct AppInfo {
    /// Заголовок по умолчанию.
    pub name: String,
    /// Идентификатор приложения и его каталогов.
    pub id: String,
    /// Версия приложения для раздела со сведениями.
    pub version: String,
}

impl AppInfo {
    /// Формирует начальный идентификатор из заголовка. Задайте постоянный id перед выпуском.
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let slug: String = name
            .chars()
            .map(|ch| {
                if ch.is_alphanumeric() {
                    ch.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        Self {
            id: format!("tn.{slug}"),
            name,
            version: String::new(),
        }
    }

    /// Проверяет, что id состоит из непустых сегментов и не меняет путь.
    pub fn validate(&self) -> io::Result<()> {
        if self.name.trim().is_empty()
            || self.id.len() > 200
            || self.id.split('.').any(|s| {
                s.is_empty()
                    || !s.chars().any(char::is_alphanumeric)
                    || !s
                        .chars()
                        .all(|c| c.is_alphanumeric() || matches!(c, '-' | '_'))
            })
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid application name or id",
            ));
        }
        Ok(())
    }
}

/// Каталоги одной программы. Создаются по мере записи.
#[derive(Clone, Debug)]
pub struct AppPaths {
    /// Конфигурация.
    pub config: PathBuf,
    /// Локальные данные.
    pub data: PathBuf,
    /// Восстанавливаемый кэш.
    pub cache: PathBuf,
    /// Диагностические журналы приложения.
    pub logs: PathBuf,
}

impl AppPaths {
    /// Выбирает каталоги пользователя с учётом правил платформы.
    pub fn for_app(app: &AppInfo) -> io::Result<Self> {
        app.validate()?;
        let root = |path: Option<PathBuf>| {
            path.map(|p| p.join(&app.id)).ok_or_else(|| {
                io::Error::new(io::ErrorKind::NotFound, "user directory is unavailable")
            })
        };
        let data = root(dirs::data_local_dir())?;
        Ok(Self {
            config: root(dirs::config_dir())?,
            cache: root(dirs::cache_dir())?,
            logs: data.join("logs"),
            data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_path_components() {
        let mut info = AppInfo::new("Мой проект");
        info.validate().unwrap();
        for bad in [
            "", ".", "..", ".app", "a..b", "a/b", "/app", "C:\\app", "../a",
        ] {
            info.id = bad.into();
            assert!(info.validate().is_err(), "{bad}");
        }
    }
}
