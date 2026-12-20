# Интеграция с рабочим столом

Добавьте `features = ["desktop"]` к зависимости `tnengine`. Функция даёт модуль `tnengine::desktop` и импорт `desktop` из prelude. Приложение само выбирает, какие функции использовать. Вызов `Application::id` задаёт постоянный идентификатор. Оболочка передаёт этот ID и имя приложения в GPUI до открытия окна.

## Уведомления

Вызов `desktop::notify("export", tr(cx, "app-ready"), details, cx)` отправляет системное уведомление. Не включайте в него личные данные. Рабочий стол может показывать текст на экране блокировки или запретить уведомления. Для повторного сообщения с тем же тегом поддерживается замена, а `desktop::dismiss("export", cx)` запрашивает удаление. Действия доступны через `desktop::SystemNotification`, `cx.show_system_notification` и `cx.on_system_notification_response`. Для сообщений внутри окна остаётся `ui::notify`.

## Трей и сочетания

Создайте одну сущность на приложение и храните её у корневого представления. Завершайте работу через собственную проверку несохранённых данных.

```rust
use tnengine::desktop::{Desktop, DesktopEvent, Shortcut, Tray};

let desktop = cx.new(|_| Desktop::default());
cx.observe(&desktop, |_, _, cx| cx.notify()).detach();
cx.subscribe_in(&desktop, window, |_, _, event: &DesktopEvent, w, cx| {
    match event {
        DesktopEvent::Activate => { cx.activate(true); w.activate_window(); }
        DesktopEvent::Menu(id) | DesktopEvent::Shortcut(id) if id == "show" => {
            cx.activate(true);
            w.activate_window();
        }
        _ => {}
    }
}).detach();
let info = &cx.global::<Session>().info;
let show = tr(cx, "app-show").to_string();
let tray = Tray::new(&info.id, &info.name, 32, rgba).item("show", &show);
desktop.update(cx, |service, cx| {
    service.set_tray(Some(tray), cx);
    service.set_shortcuts([Shortcut::new("show", show, "Ctrl+Shift+K")], cx);
});
```

Здесь `rgba` содержит 32 × 32 × 4 байт RGBA8. Команды получают постоянные идентификаторы. При смене языка замените меню новыми подписями. Вызовы `set_tray(None, cx)` и `set_shortcuts([], cx)` снимают регистрацию. Состояния подключения доступны через `tray_status()` и `shortcut_status()`. Для недоступной функции оставьте действие в окне. Подключать глобальные сочетания следует только для действий, нужных вне окна.

| Система | Трей | Глобальные сочетания | Автозапуск |
| --- | --- | --- | --- |
| Linux | StatusNotifierItem по D-Bus | X11 либо портал GlobalShortcuts на Wayland | XDG autostart |
| Windows | tray-icon | global-hotkey | HKCU Run |
| macOS | tray-icon | global-hotkey | LaunchAgent текущего пользователя |

В Linux нужен запущенный хост трея. На Wayland портал запрашивает разрешение и сам выбирает итоговые клавиши. На macOS и Windows инициализируйте сущность в основном цикле GPUI. Нативные обработчики global-hotkey и tray-icon общие для процесса. Не регистрируйте их одновременно в другом модуле.

## Автозапуск

Для стандартной страницы сохраните сущность, созданную через `cx.new(desktop::AutostartSetting::new)`, и передайте её в `settings::page(cx, self.autostart.clone())`. Переключатель получает текущее состояние ОС в фоне и показывает кнопку повторной проверки при сбое. Готовый пример доступен через `cargo run -p tn-starter --features desktop`. Перед включением в рабочем профиле убедитесь, что путь к программе постоянный.

Создайте `desktop::Autostart::new(&cx.global::<Session>().info)` и передайте полученное значение фоновой задаче. Метод `enabled()` проверяет запись, а `set_enabled(true)` или `set_enabled(false)` меняет её. Вызывайте изменение только по явному действию пользователя. Показывайте ошибку операции и читайте состояние из ОС. Настройки оформления и их сброс не управляют автозапуском.

Оболочка запоминает путь к программе до проверки [обновлений](updates.md). Если включить автозапуск после установки выпуска, при следующем входе откроется новая версия. При ручном перемещении приложения повторите включение из нового пути. Исполняемый файл должен оставаться доступен при следующем входе пользователя.
