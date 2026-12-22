// SPDX-License-Identifier: MIT
//! # HexNC UI
//!
//! A small, themeable [Slint](https://slint.dev) component library for calm,
//! editorial music interfaces. Components are shipped as readable `.slint`
//! source and consume semantic tokens, so a host can keep Glasswave or map the
//! tokens onto an existing light/dark palette.
//!
//! The crate exports the raw source for documentation and tooling. A Slint
//! application normally imports [`HEXNC_UI_ENTRY`]'s source tree directly:
//!
//! ```text
//! import { HexButton, HexHomeHero, HexSongTile } from "../../hexnc-ui/ui/hexnc-ui.slint";
//! ```
//!
//! Run `cargo run --bin hexnc-ui-preview` for the interactive gallery, or pass
//! `--width 420 --height 900` to inspect the compact layout.

/// The library's semantic entry point, importable from a neighboring Slint file.
pub const HEXNC_UI_ENTRY: &str = include_str!("../ui/hexnc-ui.slint");

/// Design tokens consumed by every exported component.
pub const HEXNC_UI_TOKENS: &str = include_str!("../ui/tokens.slint");

/// Version of the source package and preview binary.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn barrel_exports_the_public_component_set() {
        for name in [
            "HexButton",
            "HexIconButton",
            "HexProgress",
            "HexNavItem",
            "HexSurface",
            "HexEyebrow",
            "HexBadge",
            "HexSectionTitle",
            "HexSongTile",
            "HexSongRow",
            "HexHomeHero",
            "HexMiniPlayer",
        ] {
            assert!(
                HEXNC_UI_ENTRY.contains(name),
                "the barrel must export {name}"
            );
        }
    }

    #[test]
    fn default_tokens_cover_every_semantic_colour_role() {
        for role in [
            "canvas",
            "canvas-tint",
            "panel",
            "panel-raised",
            "panel-soft",
            "text",
            "text-muted",
            "text-faint",
            "accent",
            "accent-strong",
            "on-accent",
            "accent-soft",
            "border",
            "border-strong",
            "success",
            "danger",
        ] {
            assert!(
                HEXNC_UI_TOKENS.contains(&format!("property <color> {role}:")),
                "missing semantic colour token: {role}"
            );
        }
    }

    #[test]
    fn package_version_is_the_first_public_preview() {
        assert_eq!(VERSION, "0.1.0");
    }
}
