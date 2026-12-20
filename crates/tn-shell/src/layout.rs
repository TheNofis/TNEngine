//! Компоновки собираются из обычных элементов GPUI.
use gpui::{App, Div, IntoElement, ParentElement, Pixels, Styled, div};
use tn_ui::{column, tokens};

/// Рабочая область с фоном и шрифтом темы.
pub fn page(cx: &App) -> Div {
    let t = tokens(cx);
    div()
        .flex()
        .flex_col()
        .size_full()
        .min_w_0()
        .min_h_0()
        .bg(t.colors.background)
        .text_color(t.colors.text)
        .text_size(t.body)
}

/// Боковая панель с вертикальной навигацией.
pub fn sidebar(cx: &App) -> Div {
    let t = tokens(cx);
    column(cx)
        .h_full()
        .bg(t.colors.sidebar)
        .border_r_1()
        .border_color(t.colors.border)
        .p(t.padding)
}

/// Две панели. Левая сохраняет заданную ширину, правая заполняет остаток.
pub fn split(width: Pixels, left: impl IntoElement, right: impl IntoElement, cx: &App) -> Div {
    page(cx)
        .flex_row()
        .child(div().w(width).h_full().flex_shrink_0().child(left))
        .child(div().flex_1().min_w_0().h_full().child(right))
}

/// Строка боковой навигации. Выбор и смену экрана контролирует приложение.
pub fn nav_item(
    id: impl Into<gpui::ElementId>,
    icon: gpui_kit_assets::IconName,
    label: impl Into<gpui::SharedString>,
    selected: bool,
    cx: &App,
) -> gpui_component::button::Button {
    use gpui_component::{
        Icon, Selectable,
        button::{Button, ButtonVariants},
    };
    let label = label.into();
    let t = tokens(cx);
    let color = if selected {
        t.colors.accent
    } else {
        t.colors.text
    };
    let mut button = Button::new(id)
        .ghost()
        .border_1()
        .border_color(t.colors.border.opacity(0.))
        .w_full()
        .h(t.control + t.gap)
        .accessibility_label(label.clone())
        .selected(selected)
        .aria_selected(selected)
        .tab_stop(true)
        .child(
            tn_ui::row(cx)
                .w_full()
                .gap(t.gap + gpui::px(3.))
                .text_color(color)
                .child(Icon::new(icon).size(t.body + gpui::px(2.)))
                .child(div().min_w_0().truncate().child(label)),
        );
    if selected {
        button = button.bg(t.colors.selected);
    }
    button
}
