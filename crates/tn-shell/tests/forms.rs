//! Поведение формы в окне GPUI без дисплея.
#![cfg(target_os = "linux")]

use gpui::{AppContext, Context, Entity, Focusable, IntoElement, QuitMode, Render, Window};
use gpui_component::{ActiveTheme, form::v_form, input::InputEvent};
use std::{cell::Cell, rc::Rc};
use tn_core::{Form, Rule, ValidationError, i18n::Catalog};
use tn_ui::{FormInputs, FormSubmit, Translations};

struct Page {
    fields: Entity<FormInputs<&'static str>>,
    submissions: usize,
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let fields = self.fields.read(cx);
        v_form()
            .child(fields.field("name", "Name", cx))
            .child(fields.field("email", "Email", cx))
    }
}

#[test]
fn invalid_form_focuses_the_first_error_and_enter_submits_once() {
    let passed = Rc::new(Cell::new(false));
    let finished = passed.clone();
    gpui_platform::headless()
        .with_quit_mode(QuitMode::Explicit)
        .with_assets(gpui_kit_assets::AllAssets)
        .run(move |cx| {
            gpui_component::init(cx);
            cx.set_global(Translations(Catalog::new(&[]).unwrap()));
            let window = cx.open_window(Default::default(), |w, cx| {
                tn_ui::theme::apply_theme(tn_core::Theme::default(), w, cx);
                assert_eq!(cx.theme().danger, tn_ui::tokens(cx).colors.danger);
                cx.new(|cx| {
                    let form = Form::new().field("name", "", [Rule::Required]).field(
                        "email",
                        "invalid",
                        [Rule::Email],
                    );
                    let fields = cx.new(|cx| FormInputs::new(form, w, cx));
                    cx.subscribe(&fields, |this: &mut Page, _, _: &FormSubmit, _| {
                        this.submissions += 1
                    })
                    .detach();
                    Page {
                        fields,
                        submissions: 0,
                    }
                })
            });
            cx.spawn(async move |cx| {
                let window = window.await.unwrap();
                window
                    .update(cx, |page, w, cx| {
                        page.fields.update(cx, |f, cx| {
                            assert_eq!(f.form().visible_error("name"), None);
                            f.submit(w, cx);
                            assert_eq!(
                                f.form().visible_error("name"),
                                Some(ValidationError::Required)
                            );
                            assert_eq!(
                                f.form().visible_error("email"),
                                Some(ValidationError::Email)
                            );
                            assert!(f.input("name").focus_handle(cx).is_focused(w));
                        });
                    })
                    .unwrap();
                window
                    .update(cx, |page, w, cx| {
                        assert_eq!(page.submissions, 0);
                        page.fields.update(cx, |f, cx| {
                            f.set("name", "Test", w, cx);
                            f.set("email", "ok@example.org", w, cx);
                            f.input("email").update(cx, |_, cx| {
                                cx.emit(InputEvent::PressEnter {
                                    secondary: false,
                                    shift: false,
                                })
                            });
                        });
                    })
                    .unwrap();
                window
                    .update(cx, |page, w, cx| {
                        assert_eq!(page.submissions, 1);
                        page.fields.update(cx, |f, cx| {
                            f.accept(cx).unwrap();
                            f.set("name", "Edit", w, cx);
                            f.reset(w, cx);
                            assert!(!f.form().is_dirty());
                            assert_eq!(f.input("name").read(cx).value().as_ref(), "Test");
                        });
                        w.remove_window();
                    })
                    .unwrap();
                finished.set(true);
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
    assert!(passed.get());
}
