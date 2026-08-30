# Changelog

## [1.1.0] - 2026-08-31

### Features

- Added: centered, scrollable keyboard shortcuts popup with `~` toggle and keyboard navigation

### Bug Fixes

- Fixed: SPARC64 builds by replacing the system-seeded thread RNG with a locally seeded `SmallRng`

### Maintenance

- Updated: Cargo dependencies to crossterm 0.29, rand 0.10, and thiserror 2.0 with the required API adaptations
- Trimmed: Cargo dependency features to remove unused transitive crates
- Updated: pinned GitHub Actions versions across CI and release jobs

## [1.0.1] - 2026-08-26

### Added

- Nix flake package, app, and development shell for x86_64 and ARM64 Linux, with a locked nixpkgs input, CI validation, and bilingual installation instructions

### Fixed

- Status overlay now shows the current FPS when decreasing at the minimum or increasing at the maximum limit

## [1.0.0] - 2026-08-24

### Added

- Animated Matrix-style terminal rain with independent resize-aware streams, alternate-screen rendering, optional TTY output, and terminal state restoration
- CLI options for Deep Mode, asynchronous and old-style scrolling, live character mutation, Japanese, lambda, and legacy X-window character modes, bold rendering, named colors, rainbow mode, lock, screensaver, and Linux console support
- Deep Mode with a distance-based RGB tail fade and smooth near, middle, and far parallax
- Runtime controls for mode toggles, simulation speed, render FPS, pause, lock, and colors with transient status overlays and English QWERTY / Russian ЙЦУКЕН key-position support
- `matrixr` library and executable with bilingual README documentation (EN/RU), an animated SVG icon, and preview assets
- GitHub Actions CI and release automation for cross-platform binaries, Debian and Snap packages, checksums, and signed build provenance
