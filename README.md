# sudoku-rs

A sudoku project written in rust.

This repository is a cargo workspace (aka "monorepo").
The key components of this project are:

- `sudoku-gen` (in path [crates/generator](crates/generator))
  A library to generate sudoku puzzles.
- `sudoku-bevy` (in path [crates/bevy-game](crates/bevy-game))
  A GUI game using the bevy game engine.
- `sudoku-dioxus` (in path [crates/dioxus-game](crates/dioxus-game))
  A lightweight GUI game using dioxus; runs in a browser (installable PWA) or as a desktop app.
