use crate::{Session, preferences};
use gpui::{
    App, AppContext, AssetSource, Bounds, Context, QuitMode, Render, SharedString, TitlebarOptions,
    Window, WindowBounds, WindowOptions, px, size,
};
use gpui_component::Root;
use gpui_kit_assets::AllAssets;
use std::{borrow::Cow, cell::RefCell, rc::Rc};
use tn_core::{AppInfo, AppPaths, Preferences, Theme, ThemeMode, i18n::Catalog};
use tn_ui::{Translations, notify, theme::apply_theme, tr};

struct Assets(Option<Box<dyn AssetSource>>);
impl AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let Some(custom) = &self.0 else {
            return AllAssets.load(path);
        };
        match custom.load(path) {
            Ok(Some(data)) => Ok(Some(data)),
            Ok(None) => AllAssets.load(path),
            Err(error) => AllAssets.load(path).map_err(|_| error),
        }
    }
    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut files = AllAssets.list(path)?;
        if let Some(custom) = &self.0 {
            files.extend(custom.list(path)?);
            files.sort();
            files.dedup();
        }
        Ok(files)
    }
}

type CloseGuard = Box<dyn Fn(&mut Window, &mut App) -> bool>;
type WindowSetup = Box<dyn FnOnce(&mut WindowOptions, &mut App)>;

/// Настройка стандартного окна. Приложение владеет своим корневым представлением.
pub struct Application {
    info: AppInfo,
    defaults: Preferences,
    resources: Vec<(&'static str, &'static str)>,
    assets: Assets,
    size: (f32, f32),
    minimum: (f32, f32),
    close: Option<CloseGuard>,
    setup: Option<WindowSetup>,
    quit: QuitMode,
    #[cfg(feature = "updates")]
    updates: Option<crate::updates::Updates>,
}

impl Application {
    /// Начальная конфигурация с системным режимом темы и языком ОС.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            info: AppInfo::new(name),
            defaults: Preferences::default(),
            resources: Vec::new(),
            assets: Assets(None),
            size: (1080., 720.),
            minimum: (640., 440.),
            close: None,
            setup: None,
            quit: QuitMode::LastWindowClosed,
            #[cfg(feature = "updates")]
            updates: None,
        }
    }
    /// Постоянный идентификатор для каталогов и оконной системы.
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.info.id = id.into();
        self
    }
    /// Версия приложения.
    pub fn version(mut self, version: impl Into<String>) -> Self {
        self.info.version = version.into();
        self
    }
    /// Включает обновления программы из её собственного репозитория GitHub.
    /// Требуется версия приложения из `env!("CARGO_PKG_VERSION")`.
    #[cfg(feature = "updates")]
    pub fn updates(mut self, config: crate::updates::Updates) -> Self {
        self.updates = Some(config);
        self
    }

    /// Тема первого запуска и сброса.
    pub fn theme(mut self, theme: Theme) -> Self {
        self.defaults.theme = theme;
        self
    }
    /// Полный набор начальных предпочтений.
    pub fn defaults(mut self, defaults: Preferences) -> Self {
        self.defaults = defaults;
        self
    }
    /// Добавляет ресурс Fluent, обычно через `include_str!`.
    pub fn locale(mut self, tag: &'static str, ftl: &'static str) -> Self {
        self.resources.push((tag, ftl));
        self
    }
    /// Ресурсы программы имеют приоритет над встроенными пиктограммами.
    pub fn assets(mut self, assets: impl AssetSource) -> Self {
        self.assets = Assets(Some(Box::new(assets)));
        self
    }
    /// Начальная ширина и высота в логических пикселях.
    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.size = (w, h);
        self
    }
    /// Минимальная ширина и высота окна.
    pub fn min_size(mut self, w: f32, h: f32) -> Self {
        self.minimum = (w, h);
        self
    }
    /// Дополнительные параметры окна, включая собственную рамку.
    pub fn configure_window(
        mut self,
        f: impl FnOnce(&mut WindowOptions, &mut App) + 'static,
    ) -> Self {
        self.setup = Some(Box::new(f));
        self
    }
    /// Определяет поведение после закрытия последнего окна.
    pub fn quit_mode(mut self, mode: QuitMode) -> Self {
        self.quit = mode;
        self
    }
    /// Возврат false оставляет окно открытым при попытке его закрыть.
    pub fn on_close(mut self, guard: impl Fn(&mut Window, &mut App) -> bool + 'static) -> Self {
        self.close = Some(Box::new(guard));
        self
    }

    /// Запускает цикл событий и возвращает ошибку при сбое инициализации окна.
    pub fn run<V: Render + 'static>(
        self,
        build: impl FnOnce(&mut Window, &mut Context<V>) -> V + 'static,
    ) -> gpui::Result<()> {
        #[cfg(feature = "updates")]
        if let Some(updates) = &self.updates {
            updates.validate(&self.info)?;
        }
        tn_core::init_logging();
        let paths = AppPaths::for_app(&self.info)?;
        // Запоминаем путь до фоновой замены программы. При ошибке сам
        // автозапуск повторит запрос, когда пользователь откроет настройки.
        #[cfg(feature = "desktop")]
        let _ = crate::desktop::launch_path();
        let mut catalog = Catalog::new(&self.resources)?;
        let session = Session::load(self.info, paths, self.defaults);
        catalog.select(session.preferences.language.as_deref());
        let error = Rc::new(RefCell::new(None));
        let result = error.clone();
        gpui_platform::application()
            .with_assets(self.assets)
            .with_quit_mode(self.quit)
            .run(move |cx| {
                cx.set_app_identity(&session.info.id, &session.info.name);
                gpui_component::init(cx);
                gpui_component::set_locale(catalog.language());
                cx.set_global(Translations(catalog));
                let (w, h) = self.size;
                let (min_w, min_h) = self.minimum;
                let bounds = Bounds::centered(None, size(px(w.max(min_w)), px(h.max(min_h))), cx);
                let mut options = WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(min_w), px(min_h))),
                    titlebar: Some(TitlebarOptions {
                        title: Some(session.info.name.clone().into()),
                        ..Default::default()
                    }),
                    app_id: Some(session.info.id.clone()),
                    ..Default::default()
                };
                let notice = session.notice;
                cx.set_global(session);
                #[cfg(feature = "updates")]
                if let Some(updates) = self.updates {
                    crate::updates::init(updates, cx);
                }
                if let Some(setup) = self.setup {
                    setup(&mut options, cx)
                }
                let open = cx.open_window(options, move |window, cx| {
                    apply_theme(preferences(cx).theme, window, cx);
                    window
                        .observe_window_appearance(|w, cx| {
                            let theme = preferences(cx).theme;
                            if theme.mode == ThemeMode::System {
                                apply_theme(theme, w, cx);
                            }
                        })
                        .detach();
                    if let Some(guard) = self.close {
                        window.on_window_should_close(cx, guard)
                    }
                    let view = cx.new(|cx| build(window, cx));
                    let root = cx.new(|cx| Root::new(view, window, cx));
                    if let Some(key) = notice {
                        window.defer(cx, move |w, cx| notify(tr(cx, key), w, cx));
                    }
                    root
                });
                cx.spawn(async move |cx| match open.await {
                    Ok(_) => {
                        #[cfg(feature = "updates")]
                        cx.update(crate::updates::start);
                    }
                    Err(err) => {
                        *error.borrow_mut() = Some(err);
                        cx.update(|cx| cx.quit());
                    }
                })
                .detach();
                cx.activate(true);
            });
        if let Some(err) = result.borrow_mut().take() {
            return Err(err);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn application_assets_do_not_remove_icons() {
        let assets = Assets(Some(Box::new(())));
        assert!(assets.load("icons/search.svg").unwrap().is_some());
        assert!(assets.load("unknown.tn").is_err());
    }
}
