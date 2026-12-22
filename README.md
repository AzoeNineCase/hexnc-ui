# HexNC UI

A quiet, editorial Slint component library for music interfaces. **v0.1.0** is the first public preview: a small semantic token set, twelve native components, and a complete home-screen vertical slice extracted from HexNC.

[![HexNC UI desktop preview](screenshots/preview-1440.png)](screenshots/preview-1440.png)

*Gallery preview at 1440 × 900 logical pixels, captured at 150% Windows scaling (2182 × 1406).*

## What is in 0.1.0

- **Slint-native, not embedded web UI.** Components inherit Slint rectangles/layouts and use native touch areas, layout constraints and accessibility metadata.
- **One semantic palette.** `HexTokens` exposes 16 colour roles, a 4px spacing rhythm, corner radii and the desktop rail width. Components consume the roles instead of hard-coded page colours, so a host can map its own light/dark theme.
- **Editorial rhythm.** Warm paper-like surfaces, restrained accent use, compact uppercase metadata and generous hierarchy for hero and song-list content.
- **Responsive by construction.** The home hero has wide and compact compositions; the mini player changes density by available width. The preview swaps to a compact layout at narrow widths.
- **A real app slice.** HexNC's Rust + Slint host uses these components on its home screen today. The rest of that app's screens still use its existing local Slint; they are not part of this package yet.

### Components

| Area | Exports |
| --- | --- |
| Surfaces and type | `HexSurface`, `HexEyebrow`, `HexBadge`, `HexSectionTitle` |
| Controls | `HexButton`, `HexIconButton`, `HexProgress`, `HexNavItem` |
| Song content | `HexSongTile`, `HexSongRow` |
| Compositions | `HexHomeHero`, `HexMiniPlayer` |
| Tokens | `HexTokens` |

The source files are the API. `ui/hexnc-ui.slint` is the barrel; its sub-files are `ui/tokens.slint` and `ui/components/*.slint`. The Rust crate re-exports `HEXNC_UI_ENTRY`, `HEXNC_UI_TOKENS` and `VERSION` for tooling that wants to inspect or ship the source.

## Try the gallery

Requirements: Rust 1.95 or newer (edition 2024) and Slint 1.19.

```sh
cargo run --bin hexnc-ui-preview
cargo run --bin hexnc-ui-preview -- --width 420 --height 900
```

The preview is a self-contained gallery: responsive navigation rail/bottom bar, a populated home hero, both song-item styles and the mini player. Clicking its controls is harmless and does not touch a music library.

Run the checks with `cargo test`. The three unit checks cover the public barrel, every semantic colour role and the `0.1.0` package version. The preview itself is the manual visual check.

## Use it in a Slint app

HexNC UI currently ships as readable `.slint` source with a Cargo package. It is not an embeddable HTML view and does not require a JavaScript runtime. For 0.1.0, use the repository as a checkout/path dependency (the package is not published to crates.io).

```slint
import { HexTokens, HexButton, HexHomeHero, HexSongTile } from "../hexnc-ui/ui/hexnc-ui.slint";

export component Example inherits Window {
    width: 960px;
    height: 640px;
    background: HexTokens.canvas;

    VerticalLayout {
        HexHomeHero {
            title: "Night drive";
            subtitle: "Your favourites, in order";
            status: "12 songs · 46 min";
            has-track: true;
            playing: false;
            elapsed: "1:08";
            duration: "3:42";
            progress: 0.31;
            toggle-play => { /* start or pause */ }
            previous => { /* previous track */ }
            next => { /* next track */ }
            open-player => { /* open the full player */ }
            toggle-favorite => { /* toggle favourite */ }
        }
        HexButton { label: "View play history"; leading: "→"; clicked => { /* navigate */ } }
    }
}
```

For a Rust host that compiles them together, the usual setup is a `slint-build` build script similar to this repository's `build.rs`, plus `slint::include_modules!()`. HexNC itself points its main window at `../../../hexnc-ui/ui/hexnc-ui.slint` (relative to `rust-core/ui-prototype/ui/main.slint`) and compiles the same files on Windows and Android.

### Theme it

`HexTokens` has these roles:

- Surfaces: `canvas`, `canvas-tint`, `panel`, `panel-raised`, `panel-soft`
- Text: `text`, `text-muted`, `text-faint`
- Accent: `accent`, `accent-strong`, `on-accent`, `accent-soft`
- Edges and status: `border`, `border-strong`, `success`, `danger`
- Rhythm: `space-1` … `space-6`, `radius-sm`, `radius-md`, `radius-lg`, `radius-xl`, `radius-pill`, `rail-width`

The built-in defaults are the cool Glasswave palette. A host may set the global's `in-out` properties to its resolved colours and sizes at runtime; HexNC maps its Glasswave and Nightwave palettes into the same roles. Every exported component reads these roles rather than a host-specific type. The preview and the HexNC host both demonstrate this bridge.

### Accessibility

Buttons and navigation items expose an `accessible-name`; interactive song tiles and rows expose button accessibility semantics. Default labels follow the visible text where possible, and components accept an explicit `accessible-name` where the visual content alone would be ambiguous. Keyboard focus behaviour, complete screen-reader audits and Android TalkBack checks remain roadmap work for a future release.

## Scope and compatibility

- **Version:** Rust crate `0.1.0`; SemVer applies from the first public preview.
- **Toolchain:** Rust 1.95+, edition 2024, Slint 1.19.
- **Platforms:** built into HexNC on Windows and Android arm64. The gallery is desktop-first; the shared components use only portable Slint language features.
- **Not yet included:** other full app screens, input/form controls beyond the listed set, a theming editor, RTL text audit, and a stable JSON/spec pipeline. Those remain in HexNC itself or future `hexnc-ui` releases.
- **Package status:** source-first preview; crates.io publishing is not enabled.

## Development

```text
ui/hexnc-ui.slint       public barrel and component exports
ui/tokens.slint         semantic tokens
ui/components/          Slint source for each component family
preview/preview.slint   gallery used by the preview binary
src/lib.rs              exported source/version constants and unit checks
src/main.rs             hexnc-ui-preview CLI
screenshots/            release-quality gallery capture
```

The component source carries SPDX identifiers. Changes should keep the barrel, token test and preview compiling on every supported target; the host app's regression checks live in the HexNC repository.

## License

[MIT](LICENSE) © 2026 HexNC contributors. Slint is a separate project with its own license; this repository only depends on the `slint` crate for the preview/application runtime.
