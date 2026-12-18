# Changelog

All notable changes to this project are documented here.
Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versioning: [SemVer](https://semver.org/).

## [Unreleased]

### Changed
- Each new hand of three pieces now always contains at least one piece that can be
  placed on the board, so a hand can no longer end the game on arrival.

## [0.2.0] - 2026-12-18

### Added
- New shapes: J, two staircases (S and Z), 3-cell corner, bars of 4 and 5,
  2×3 rectangle, 3×3 square, 5-cell corner and 3-cell diagonal.
- Every shape spawns in any of its rotations: 15 shapes, 37 orientations.
  The shape is drawn first, then its orientation. Players cannot rotate pieces.
- New logo and favicon on the web version.

### Changed
- The horizontal and vertical bars are now two orientations of the same shape.
- Long pieces are shrunk in the tray so they stay inside their slot.
- On touch screens, tall pieces are held higher above the finger.
- **The high score restarts from zero**: the new pieces make older records
  incomparable. The games-played counter is kept.

## [0.1.1] - 2026-12-14

### Added
- Downloadable binaries for Linux, Windows and macOS (Apple Silicon and Intel),
  built automatically for each tag. No gameplay change.

## [0.1.0] - 2026-12-14

First playable Rust version of Cod'Blast.

### Added
- 8×8 board, 6 pieces, tray refilled once all three are placed.
- Mouse and touch drag & drop with a ghost preview.
- Simultaneous row and column clears, streak scoring, game over detection.
- Clear particles and floating score popups.
- Home, Game over, Stats and About screens; high score and games played are saved.
- Rust-orange theme.
- Desktop and WebAssembly builds, deployed to GitHub Pages.

[Unreleased]: https://github.com/maximemlly/codblast-rs/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/maximemlly/codblast-rs/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/maximemlly/codblast-rs/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/maximemlly/codblast-rs/releases/tag/v0.1.0
