//! Оболочка приложения и стандартные компоновки TNEngine.
mod application;
pub mod layout;
mod runtime;

pub use application::Application;
pub use gpui_platform as platform;
pub use runtime::{Session, preferences};
