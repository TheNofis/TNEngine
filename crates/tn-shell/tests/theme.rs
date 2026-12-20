//! Смена настроек движения и акцента в уже работающем окне GPUI.
#![cfg(target_os = "linux")]

use gpui::{AppContext, Context, IntoElement, QuitMode, Render, Window};
use gpui_component::ActiveTheme;
use std::{cell::Cell, rc::Rc};
use tn_core::{Accent, Theme, ThemeMode};
use tn_ui::{theme::apply_theme, tokens};

struct Preview;

impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::div()
    }
}

#[test]
fn theme_respects_motion_preferences_and_search_contrast() {
    let checked = Rc::new(Cell::new(false));
    let finished = checked.clone();
    gpui_platform::headless()
        .with_quit_mode(QuitMode::Explicit)
        .with_assets(gpui_kit_assets::AllAssets)
        .run(move |cx| {
            gpui_component::init(cx);
            let window = cx.open_window(Default::default(), |w, cx| {
                let mut theme = Theme::new().mode(ThemeMode::Dark).accent(Accent::Amber);
                theme.animations = false;
                apply_theme(theme, w, cx);
                assert!(!tokens(cx).animations);
                assert!(cx.theme().motion.duration_normal.is_zero());
                assert_eq!(cx.theme().warning, tokens(cx).colors.warning);
                assert_eq!(cx.theme().success, tokens(cx).colors.success);
                assert_eq!(cx.theme().danger, tokens(cx).colors.danger);
                assert_eq!(
                    cx.theme().list_highlight_foreground,
                    tokens(cx).colors.accent
                );

                // Системное ограничение может измениться без новой темы.
                cx.set_reduce_motion(true);
                theme.animations = true;
                theme.mode = ThemeMode::Light;
                theme.accent = Accent::Violet;
                apply_theme(theme, w, cx);
                assert!(!tokens(cx).animations);
                assert_eq!(cx.theme().warning, tokens(cx).colors.warning);
                assert_eq!(cx.theme().success, tokens(cx).colors.success);
                assert_eq!(cx.theme().danger, tokens(cx).colors.danger);
                assert_eq!(
                    cx.theme().list_highlight_foreground,
                    tokens(cx).colors.accent
                );
                cx.set_reduce_motion(false);
                assert!(tokens(cx).animations);
                assert!(!cx.theme().motion.duration_normal.is_zero());
                cx.set_reduce_motion(true);
                assert!(!tokens(cx).animations);
                cx.new(|_| Preview)
            });
            cx.spawn(async move |cx| {
                window
                    .await
                    .unwrap()
                    .update(cx, |_, w, _| w.remove_window())
                    .unwrap();
                finished.set(true);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    assert!(checked.get());
}
