---
name: TNEngine
description: Shared native desktop design system for TheNofis Rust and GPUI applications.
colors:
  graphite-background: "#17181B"
  graphite-surface: "#202126"
  graphite-sidebar: "#111215"
  graphite-text: "#F4F5F7"
  graphite-muted: "#A9ABB5"
  slate-background: "#192028"
  slate-surface: "#222C36"
  midnight-background: "#101629"
  warm-background: "#211E1A"
  teal-accent-dark: "#68DDC6"
  blue-accent-dark: "#8DB6FF"
  amber-accent-dark: "#FFC267"
  danger-dark: "#FF9696"
  success-dark: "#85D69B"
typography:
  title:
    fontFamily: "Inter, Noto Sans, sans-serif"
    fontSize: "25px"
    fontWeight: 600
  heading:
    fontFamily: "Inter, Noto Sans, sans-serif"
    fontSize: "17px"
    fontWeight: 600
  body:
    fontFamily: "Inter, Noto Sans, sans-serif"
    fontSize: "15px"
    fontWeight: 400
  caption:
    fontFamily: "Inter, Noto Sans, sans-serif"
    fontSize: "13px"
    fontWeight: 400
rounded:
  control: "7px"
  panel: "11px"
  swatch: "999px"
spacing:
  compact: "6px"
  normal: "8px"
  comfortable: "10px"
  panel: "16px"
components:
  button-primary:
    backgroundColor: "{colors.teal-accent-dark}"
    textColor: "#10141B"
    rounded: "{rounded.control}"
    height: "35px"
  button-danger:
    backgroundColor: "{colors.danger-dark}"
    textColor: "#10141B"
    rounded: "{rounded.control}"
    height: "35px"
  panel:
    backgroundColor: "{colors.graphite-surface}"
    rounded: "{rounded.panel}"
    padding: "{spacing.panel}"
  sidebar:
    backgroundColor: "{colors.graphite-sidebar}"
  selected-navigation:
    backgroundColor: "#273A3A"
    textColor: "{colors.teal-accent-dark}"
    rounded: "{rounded.control}"
---

## Overview

**Creative North Star: “The Working Palette.”** TNEngine is a practical visual system for tools that users operate for long sessions. The interface stays quiet enough for the task while color, spacing, and state remain legible at a glance. Each application chooses a starting palette and accent without changing the shared vocabulary.

**Key Characteristics:**

- Semantic colors carry action, selection, focus, success, warning, and failure.
- Tonal layers distinguish the work area, surface, navigation rail, controls, hover, and border.
- Inter or an installed sans-serif provides a compact, readable hierarchy.
- The system is native-first, keyboard-accessible, and usable in narrow windows.

## Colors

Four palette families are available: Graphite, Slate, Midnight, and Warm. Each supports system, light, and dark appearance modes. Blue, Amber, Green, Violet, Rose, and Teal are semantic accents. Use `tokens(cx).colors` instead of literals in application views.

**The Semantic Color Rule.** Accent is reserved for primary actions, current selection, focus, and meaningful status. Danger and warning describe state, never decoration.

## Typography

The shared type ramp uses a 15px body, 13px caption, 17px section heading, and 25px page title. Weights step from regular body text to semibold headings. The runtime prefers Inter and falls back to Noto Sans or the platform sans.

**The Scale Rule.** Use the shared text helpers before introducing a local size. Keep supporting text quieter through the muted semantic color, not through reduced contrast.

## Layout

Use the `page`, `sidebar`, `split`, and `nav_item` helpers for native desktop shells. The standard shell has a navigation rail, a top context row when needed, and a scrollable work area. At narrow widths navigation collapses to icon buttons while preserving accessible labels. Compact, normal, and comfortable density adjust control height and gaps without changing the text scale.

## Elevation & Depth

The system uses tonal layering and one-pixel borders as its default depth language. Panels sit on the work surface through a distinct fill and border. Dialogs and notifications are reserved for interruptions and important transient feedback.

## Shapes

Controls use a 7px radius, panels 11px, and circular color swatches. Keep interactive targets at the shared control height and provide focus rings through gpui-component. Avoid arbitrary corner values in application screens.

## Components

Use `ui::button`, `ui::icon_button`, `ui::input`, `ui::search`, `ui::toggle`, `ui::setting_row`, `ui::state_view`, `ui::notify`, and `ui::confirm`. Compose repeated screens with `row`, `column`, `panel`, `card`, `divider`, `title`, `heading`, and `caption`. The settings module provides appearance, language, density, font size, animation, reset, and application-specific switch rows.

## Do's and Don'ts

- Do read colors from `tokens(cx).colors`.
- Do give every icon-only action an accessibility label and tooltip.
- Do localize application strings in both starter languages.
- Do provide empty, loading, error, disabled, and confirmation states.
- Do keep domain logic independent from GPUI.
- Don't hardcode colors in reusable application views.
- Don't perform network or file operations inside `render`.
- Don't store secrets in shared preferences.
- Don't create a new component before checking TNEngine and gpui-component.
