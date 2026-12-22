# Changelog

All notable changes to HexNC UI are recorded here. The format follows Keep a Changelog and versions follow Semantic Versioning from the first public preview.

## [0.1.0] — 2026-12-23

First public preview.

### Added

- `HexTokens`: 16 semantic colour roles, spacing scale, radii and rail width, with the Glasswave default palette.
- Native Slint components: `HexSurface`, `HexEyebrow`, `HexBadge`, `HexSectionTitle`, `HexButton`, `HexIconButton`, `HexProgress`, `HexNavItem`, `HexSongTile`, `HexSongRow`, `HexHomeHero` and `HexMiniPlayer`.
- Responsive gallery preview (`hexnc-ui-preview`) with wide and compact layouts.
- Exported `HEXNC_UI_ENTRY`, `HEXNC_UI_TOKENS` and `VERSION` source/version constants.
- MIT license and integration documentation.

### Integrated

- HexNC Rust + Slint v0.1.0 home screen uses the shared library for its hero, recent-song items, navigation and mini player, while keeping the existing application callbacks and data behavior intact.

[0.1.0]: https://github.com/AzoeNineCase/hexnc-ui/releases/tag/v0.1.0
