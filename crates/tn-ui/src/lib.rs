//! Визуальный язык и компоненты TNEngine.
pub use gpui;
pub use gpui_component as components;
pub use gpui_kit_assets as assets;
pub mod theme;
pub use theme::{Colors, Tokens, tokens};
mod forms;
pub use forms::{FormInputs, FormSubmit};
mod text;
mod widgets;

pub use text::{Translations, tr, tr_args};
pub use widgets::*;
