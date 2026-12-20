//! TNEngine — фреймворк для нативных приложений TheNofis.
pub use tn_core as core;
pub use tn_shell as shell;
pub use tn_shell::jobs;
pub use tn_ui as ui;
pub use tn_ui::{assets, components, gpui};

/// Импорты для обычного экрана приложения.
pub mod prelude {
    pub use crate::assets::IconName;
    pub use crate::components::{
        Disableable, Icon, Selectable, Sizable,
        button::ButtonVariants,
        input::{InputEvent, InputState},
    };
    pub use crate::core::{
        Accent, Density, Form, Palette, Preferences, Rule, Theme, ThemeMode, ValidationError,
        i18n::FluentArgs,
    };
    pub use crate::gpui::{App, Context, Entity, Window, div, prelude::*, px};
    pub use crate::jobs::{Job, JobState, Worker};
    pub use crate::shell::{
        Application, Session, layout, preferences, reset_preferences, settings, update_preferences,
    };
    pub use crate::ui::{self, FormInputs, FormSubmit, tokens, tr, tr_args};
}
