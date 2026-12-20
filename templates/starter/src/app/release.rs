use tnengine::{gpui, prelude::*};

// Укажите репозиторий программы и только открытый ключ из tn-release.
const REPOSITORY: &str = "";
const PUBLIC_KEY: &str = "";

pub(super) fn configure(app: Application) -> gpui::Result<Application> {
    let repo = REPOSITORY.trim();
    let key = PUBLIC_KEY.trim();
    if repo.is_empty() && key.is_empty() {
        return Ok(app);
    }
    let updates = Updates::github(repo, env!("CARGO_BIN_NAME"), key)?;
    Ok(app.updates(updates))
}

#[test]
fn release_configuration_is_valid_without_contacting_github() {
    configure(Application::new(env!("CARGO_PKG_NAME"))).unwrap();
}
