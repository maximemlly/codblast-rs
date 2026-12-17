<div align="center">
  <img src="web/logo.png" alt="COD'BLAST" width="40%">

# COD'BLAST RS

**A Block Blast inspired puzzle game, rewritten in Rust.**

[![CI](https://github.com/maximemlly/codblast-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/maximemlly/codblast-rs/actions/workflows/ci.yml)
![Rust](https://img.shields.io/badge/Rust-F74C00?logo=rust&logoColor=white)
![License](https://img.shields.io/badge/license-MIT-CE422B)

[▶ Play in your browser](https://codblast-rs.maxime-maillary.fr/)
</div>

## How to play
Drag the three pieces at the bottom onto the 8×8 grid. Complete full rows and columns to clear them. The game ends when none of your remaining pieces fits anywhere. Pieces come in 15 shapes, spawned in any rotation (you cannot turn them yourself), and the tray is refilled only once all three are placed.

| Action | Points |
| :-- | :-- |
| One line cleared | 80 |
| Each extra line cleared at once | +50 |
| Lines cleared on consecutive turns | points × streak |

Your high score and number of games are stored locally (browser storage on the web, a local file on desktop).

## Download
Pre-built binaries for Linux, Windows and macOS (Intel + Apple Silicon) are attached to each [release](https://github.com/maximemlly/codblast-rs/releases). They are not code-signed: on macOS right-click → *Open* the first time, on Windows choose *More info → Run anyway*.

## Run it locally
### Prerequisites
- [Rust](https://rustup.rs/) (stable, Rust 1.88 or newer)
- Linux only: `sudo apt install libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev`
- macOS and Windows need nothing else.

### Desktop
```sh
git clone https://github.com/maximemlly/codblast-rs.git
cd codblast-rs
cargo run --release
```

### Web (WebAssembly)
```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
mkdir -p dist && cp web/* dist/ && cp target/wasm32-unknown-unknown/release/codblast-rs.wasm dist/
python3 -m http.server -d dist 8080   # then open http://localhost:8080
```

### Tests and checks
```sh
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## Project layout
```
src/core/   pure game logic (grid, shapes, scoring, game state) — no rendering, fully unit-tested
src/ui/     macroquad rendering, input (mouse + touch), screens, particles, storage
web/        HTML shell and JS glue used for the WebAssembly build
assets/     embedded fonts (Bungee, Geo — SIL OFL)
.github/    CI (fmt, clippy, tests, WASM build) and GitHub Pages deployment
```

## Contributing
Contributions are welcome. Work on a branch, open a pull request against `main` (direct pushes are blocked) and make sure CI is green: `cargo fmt`, `cargo clippy -- -D warnings` and `cargo test` must pass.

## Credits
Cod'Blast was originally a JavaScript school project ([game-jam-js](https://github.com/maximemlly/game-jam-js)) by:

| | Member | Role in the original |
| :---: | :--- | :--- |
| <a href="https://github.com/maximemlly"><img src="https://github.com/maximemlly.png" width="50"></a> | [**@maximemlly**](https://github.com/maximemlly) | Views / assets |
| <a href="https://github.com/thegesse"><img src="https://github.com/thegesse.png" width="50"></a> | [**@thegesse**](https://github.com/thegesse) | Logic / gameplay |
| <a href="https://github.com/devilishlyney"><img src="https://github.com/devilishlyney.png" width="50"></a> | [**@devilishlyney**](https://github.com/devilishlyney) | Integration / responsive |

Inspired by [Block Blast](https://block-blast.io/). Fonts: [Bungee](https://fonts.google.com/specimen/Bungee) and [Geo](https://fonts.google.com/specimen/Geo) (SIL Open Font License, see `assets/fonts`).

## License
[MIT](LICENSE)
