<div align="center">

# TNEngine

**Build native desktop apps with Rust and GPUI.**

[![CI](https://github.com/TheNofis/TNEngine/actions/workflows/ci.yml/badge.svg)](https://github.com/TheNofis/TNEngine/actions/workflows/ci.yml)
[![Rust 1.100.1](https://img.shields.io/badge/Rust-1.100.1-24262b?logo=rust)](rust-toolchain.toml)
[![TNEngine 0.2.0](https://img.shields.io/badge/TNEngine-0.2.0-68ddc6)](CHANGELOG.md)

[Run the gallery](#run-the-gallery) · [Create an app](#create-an-app) · [Examples](#examples) · [Documentation](#documentation)

</div>

![TNEngine Playground in light mode with a mountain lake card on a soft gradient, a floating property panel and a navigation dock](docs/images/playground.png)

TNEngine brings themed components, persistent settings, localization and background jobs to GPUI. Start with a generated project or [add TNEngine to an existing GPUI window](examples/minimal/examples/embedded.rs). Your app controls the screen layout and navigation.

## Run the gallery

```sh
git clone https://github.com/TheNofis/TNEngine.git
cd TNEngine
cargo run -p tn-gallery
```

The repository pins Rust 1.100.1 through rustup and uses the 2024 edition. On Linux, install the [X11 and Wayland development packages listed in CI](.github/workflows/ci.yml), a Vulkan driver and system fonts.

**Try the Playground.** Pick a card, button or progress indicator. Edit its properties, then switch between desktop and phone widths to see how the component fits. Change the accent color and copy the mountain lake illustration as an SVG.

| Shortcut | Action |
| --- | --- |
| `Ctrl+K` or `⌘K` on macOS | Find a section or example |
| `F6` | Move focus between navigation and content |
| Arrow keys and `Enter` | Browse and select an item |

## Create an app

With Python 3.11 or later, run these commands from the repository root to create a standalone project with its own copy of TNEngine.

```sh
python3 tools/new_app.py ../notes --id com.example.notes --vendor-engine
python3 tools/check_architecture.py ../notes
cargo test --manifest-path ../notes/Cargo.toml --locked
cargo run --manifest-path ../notes/Cargo.toml
```

Omit `--vendor-engine` to develop against your local TNEngine checkout. The [starter template](templates/starter) uses the `tnengine` crate for the application API and depends directly on `gpui` for macros.

## Themes and typography

Choose Graphite, Slate, Midnight or Warm, then adjust the accent and switch between light and dark modes. Open **Colors & type** to inspect the active theme. Select a swatch to copy its HEX value or use **Copy palette** to export all 16 named colors as tab-separated text.

![Colors and type in dark mode with four palette previews, accent swatches and the Slate surface and text colors](docs/images/colors-and-type.png)

## Examples

| Example | What to explore |
| --- | --- |
| [Minimal window](examples/minimal) | Start a GPUI app with TNEngine or attach services to your own window. |
| [Component gallery](gallery/README.md) | Try responsive layouts, keyboard navigation and live theme changes. |
| [Timer](examples/services) | Validate a form, start a background job and cancel it while the UI stays responsive. |

Run `cargo run -p tn-services` to try the timer. The default API includes `Job` for blocking work, futures and child processes, `Form` for validation rules and `FormInputs` for GPUI events.

### Optional Cargo features

| Feature | Capabilities | Generator options |
| --- | --- | --- |
| [`desktop`](docs/desktop.md) | Notifications, system tray, global shortcuts and launch at login | `--desktop` |
| [`updates`](docs/updates.md) | Signed updates from GitHub Releases, background installation and update settings | `--github OWNER/REPO --public-key HEX` |

Use the public key from `tn-release` for updates. The app only checks for updates when you configure a source.

## Workspace

| Crate | Responsibility |
| --- | --- |
| [`tnengine`](crates/tnengine) | Public API for applications |
| [`tn-core`](crates/tn-core) | Configuration, validation and translations without graphics dependencies |
| [`tn-ui`](crates/tn-ui) | Design tokens, components and form fields |
| [`tn-shell`](crates/tn-shell) | Windows, settings, background jobs and desktop integration |
| [`tn-update`](crates/tn-update) | Release verification, signing and installation |

The root [Cargo.toml](Cargo.toml) pins GPUI and component versions. Core tests run without a graphical session.

```sh
cargo check --workspace --locked
cargo test -p tn-core
```

Run `python3 tools/check_release.py` for the full release checks, including builds of two generated applications outside the workspace.

## Documentation

The detailed guides are in Russian.

- **Build an app** · [Recipes](skills/tnengine/references/recipes.md) · [Design system](DESIGN.md) · [TNEngine skill](skills/tnengine/SKILL.md)
- **Work on the engine** · [Architecture](docs/architecture.md) · [Compatibility and migration](docs/compatibility.md)
- **Ship a release** · [Release guide](docs/release.md) · [Changelog](CHANGELOG.md)
