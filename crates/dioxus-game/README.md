# Sudoku-dioxus

A lightweight Sudoku game written in rust using [dioxus](https://dioxuslabs.com)
and [sudoku-gen](../generator/).

- Board sizes 4x4, 6x6, 9x9, 12x12 and 16x16, plus jigsaw (irregular) regions up to 9x9.
- Number-first input: pick a number (or Erase), then tap cells. Toggle Notes to pencil-mark.
- The game is saved automatically (browser `localStorage` on the web, a JSON file in the
  platform data directory on desktop).
- The web build is a static site that can be installed as a PWA
  (manifest + service worker in [`public/`](public/)).

## Prerequisites

```shell
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version ^0.7 --locked
```

## Running

Web, with hot-reload (`dx serve`):

```shell
nur web
# or: dx serve -p sudoku-dioxus --platform web
```

Desktop (uses the system webview; on Linux this needs the webkit2gtk 4.1 and xdo dev packages):

```shell
cargo run -p sudoku-dioxus --no-default-features --features desktop
```

## Building for static hosting

```shell
nur web-build
# or: dx bundle -p sudoku-dioxus --platform web --release --profile web-release
```

The site is written to `target/dx/sudoku-dioxus/release/web/public/`.
Upload that folder's contents to any static host.
The `web-release` cargo profile (see the workspace `Cargo.toml`) optimizes for size;
the wasm is roughly 230 KB gzipped.

## Releasing

Run the **Release** workflow from the Actions tab on `main`, choosing the package
and which part of the version to bump (patch, minor or major). It then:

1. bumps the version in the package's `Cargo.toml` and in `Cargo.lock`,
2. commits that to `main` as `chore(release): <package> v<version>` and pushes it
   together with the tag `<package>/v<version>`,
3. builds the desktop and web bundles from that tag, publishes a GitHub release,
   and (for `sudoku-dioxus`) deploys the web build to GitHub Pages.

Pushing a `sudoku-dioxus/v*` or `sudoku-bevy/v*` tag by hand still works; bump the
version in the manifest first, so the tag and the crate version agree.

## Layout

| Path | Purpose |
|------|---------|
| `src/game.rs` | Game model and input rules (pure, unit-tested) |
| `src/generate.rs` | New-game options and puzzle generation |
| `src/edges.rs` | Region-boundary detection for borders |
| `src/save.rs` | Save format and storage backends |
| `src/ui/` | Dioxus components (menus, board, controls) |
| `assets/main.css` | All styling; portrait/landscape layout is pure CSS |
| `public/` | PWA manifest, service worker and icon (copied to the site root) |
| `index.html` | Page template (manifest link and service-worker registration) |
