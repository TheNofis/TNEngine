//! Готовые элементы возвращают обычные типы GPUI и допускают дальнейшую настройку.
use crate::{tokens, tr};
use gpui::{App, Div, ElementId, Entity, FontWeight, SharedString, Window, div, prelude::*, px};
use gpui_component::{
    Icon, Sizable, WindowExt,
    button::{Button, ButtonVariants},
    input::{Input, InputState},
    notification::Notification,
    spinner::Spinner,
    switch::Switch,
};
use gpui_kit_assets::IconName;
use std::rc::Rc;

/// Горизонтальная группа с отступами текущей плотности.
pub fn row(cx: &App) -> Div {
    div().flex().items_center().gap(tokens(cx).gap)
}

/// Вертикальная группа.
pub fn column(cx: &App) -> Div {
    div().flex().flex_col().gap(tokens(cx).gap)
}

/// Контейнер с фоном поверхности.
pub fn panel(cx: &App) -> Div {
    let t = tokens(cx);
    column(cx)
        .bg(t.colors.surface)
        .text_color(t.colors.text)
        .p(t.padding)
}

/// Самостоятельная группа с границей.
pub fn card(cx: &App) -> Div {
    let t = tokens(cx);
    panel(cx)
        .border_1()
        .border_color(t.colors.border)
        .rounded(t.panel_radius)
}

/// Горизонтальный разделитель.
pub fn divider(cx: &App) -> Div {
    div()
        .w_full()
        .h(px(1.))
        .flex_shrink_0()
        .bg(tokens(cx).colors.border)
}

/// Заголовок страницы.
pub fn title(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div()
        .text_size(t.title)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.colors.text)
        .child(text.into())
}

/// Заголовок группы.
pub fn heading(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div()
        .text_size(t.heading)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.colors.text)
        .child(text.into())
}

/// Пояснение или подпись.
pub fn caption(text: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    div()
        .text_size(t.caption)
        .text_color(t.colors.muted)
        .child(text.into())
}

/// Кнопка с текстом. Вариант и обработчик задаёт вызывающий код.
pub fn button(id: impl Into<ElementId>, label: impl Into<SharedString>, cx: &App) -> Button {
    Button::new(id)
        .label(label)
        .h(tokens(cx).control)
        .tab_stop(true)
}

/// Кнопка с пиктограммой, подсказкой и доступным именем.
pub fn icon_button(
    id: impl Into<ElementId>,
    icon: IconName,
    label: impl Into<SharedString>,
    cx: &App,
) -> Button {
    let label = label.into();
    Button::new(id)
        .ghost()
        .icon(icon)
        .size(tokens(cx).control)
        .tab_stop(true)
        .accessibility_label(label.clone())
        .tooltip(label)
}

/// Поле с внешним состоянием. Одна сущность на всё время жизни поля.
pub fn input(state: &Entity<InputState>, cx: &App) -> Input {
    Input::new(state).h(tokens(cx).control)
}

/// Поиск с очисткой. Запрос и фильтрация принадлежат экрану.
pub fn search(state: &Entity<InputState>, cx: &App) -> Input {
    input(state, cx)
        .prefix(
            Icon::new(IconName::Search)
                .small()
                .text_color(tokens(cx).colors.muted),
        )
        .cleanable(true)
}

/// Группа подписи и произвольного элемента ввода.
pub fn field(label: impl Into<SharedString>, control: impl IntoElement, cx: &App) -> Div {
    column(cx)
        .child(div().font_weight(FontWeight::MEDIUM).child(label.into()))
        .child(control)
}

/// Строка настроек с переносом управления при недостатке ширины.
pub fn setting_row(label: impl Into<SharedString>, control: impl IntoElement, cx: &App) -> Div {
    row(cx)
        .w_full()
        .justify_between()
        .flex_wrap()
        .py(tokens(cx).gap)
        .child(div().max_w_full().min_w_0().child(label.into()))
        .child(control)
}

/// Переключатель, который можно встроить в строку с внешней подписью.
pub fn toggle(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Switch {
    Switch::new(id).accessibility_label(label).checked(checked)
}

/// Состояние пустой выборки или сбоя.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Пустой результат.
    Empty,
    /// Ошибка операции.
    Error,
    /// Идёт загрузка.
    Loading,
}

/// Состояние области с пояснением. Действие повтора можно добавить через `.child(...)`.
pub fn state_view(state: State, detail: impl Into<SharedString>, cx: &App) -> Div {
    let t = tokens(cx);
    let (key, icon, color) = match state {
        State::Empty => ("tn-no-results", IconName::Inbox, t.colors.muted),
        State::Error => ("tn-error", IconName::TriangleAlert, t.colors.danger),
        State::Loading => ("tn-loading", IconName::Hourglass, t.colors.accent),
    };
    let mark = if state == State::Loading && t.animations {
        Spinner::new().large().color(color).into_any_element()
    } else {
        Icon::new(icon).large().text_color(color).into_any_element()
    };
    column(cx)
        .p(t.padding)
        .items_center()
        .justify_center()
        .child(mark)
        .child(div().font_weight(FontWeight::MEDIUM).child(tr(cx, key)))
        .child(caption(detail, cx).text_center())
}

/// Краткое сообщение в слое уведомлений корневого окна.
pub fn notify(message: impl Into<SharedString>, window: &mut Window, cx: &mut App) {
    window.push_notification(
        Notification::new().icon(IconName::Info).message(message),
        cx,
    );
}

/// Запрашивает подтверждение. Обработчик вызывается только при положительном ответе.
pub fn confirm(
    question: impl Into<SharedString>,
    window: &mut Window,
    cx: &mut App,
    accepted: impl Fn(&mut Window, &mut App) + 'static,
) {
    let question = question.into();
    let accepted = Rc::new(accepted);
    window.open_alert_dialog(cx, move |dialog, _, cx| {
        let accepted = accepted.clone();
        dialog
            .confirm()
            .title(question.clone())
            .ok_text(tr(cx, "tn-confirm"))
            .cancel_text(tr(cx, "tn-cancel"))
            .on_ok(move |_, w, cx| {
                accepted(w, cx);
                true
            })
    });
}
