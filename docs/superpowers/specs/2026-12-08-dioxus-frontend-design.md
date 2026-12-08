# Dioxus frontend — design

Date: 2026-12-08
Status: approved 2026-12-08

## Intent

The Bevy frontend works but is heavier than a Sudoku game needs. The goal is
a second, lighter frontend that is **playable on phones and desktops**.
It should be distributed mainly as a **statically hosted wasm build** that
can be installed from the browser as a PWA. Native desktop and mobile
bundles from the same code are a bonus, not a requirement for v1.

The Bevy frontend stays. It moves to `crates/bevy-game`.

Later conversations will cover themes and ambient scenes. Nothing here
should block them. In practice that means styling lives in CSS, keyed by
classes and custom properties, not inline in Rust.

## Goals (v1)

1. Rename `crates/game` to `crates/bevy-game`.
2. Add `crates/dioxus-game`: a Dioxus app that builds for the web (wasm)
   and also compiles for desktop.
3. Play every board size (4, 6, 9, 12, 16) with regular regions, and
   irregular (jigsaw) regions up to 9×9.
4. Give each region its own color, with clearly visible borders between
   regions. Borders inside a region are faint.
5. Responsive layout:
   - **Portrait:** the control group (number buttons, Notes toggle,
     Erase, Undo) sits in a row **under** the board.
   - **Landscape:** the control group sits in a column **beside** the
     board, after it in reading direction (on the right for LTR).
6. Number-first input. The player selects a number, then taps cells to
   fill them. With the Notes toggle on, taps add or remove that pencil
   mark instead. Erase and Undo work.
7. The game persists between visits: browser storage on the web, a file
   on desktop.
8. A minimal flow: Home (Continue / New game), then New game (size,
   regular or irregular, difficulty), then Playing, then Solved.

## Non-goals (v1)

- Hint and Check buttons. They exist in the Bevy layout but are not in
  the required control group. Leave them out of v1.
- Themes, ambient scenes and animations beyond simple CSS transitions.
- Anti-aliasing polish and accessibility work beyond semantic buttons.
  The user deferred these explicitly.
- Shipping Android/iOS bundles. The code must not prevent it, but v1 is
  not tested there.
- Settings and About screens.
- Highlighting cells or notes related to the selected number (coming
  soon after v1).
- Shared persistence code with the Bevy crate.

## Anti-goals (failure even if it "works")

- A web build so large or slow that installing it from a static host
  feels worse than installing the Bevy app.
- Layout driven by Rust resize listeners where CSS could do it. Orientation
  switching should be pure CSS (`@media (orientation: …)` or an
  aspect-ratio query).
- Enabling `getrandom`'s `wasm_js` feature in the `sudoku-gen` library.
  Its README warns libraries against this.

## Constraints and findings

- **Randomness on wasm.** `rand` 0.10 pulls in `getrandom` 0.4. On
  `wasm32-unknown-unknown` that needs the `wasm_js` feature. The getrandom
  README says libraries should not enable it, but crates that already
  depend on `wasm-bindgen` (Dioxus web does) may. So `dioxus-game` adds a
  target-specific dependency:
  ```toml
  [target.'cfg(all(target_arch = "wasm32", target_os = "unknown"))'.dependencies]
  getrandom = { version = "0.4", features = ["wasm_js"] }
  ```
  The builder should check whether getrandom 0.4 also needs the
  `getrandom_backend="wasm_js"` cfg flag, and add `.cargo/config.toml`
  scoped to the wasm target only if the build or runtime says so.
  `getrandom` 0.3 also appears in the lock file, through another
  dependency. If that one is reached on wasm, it needs the same feature.
- **Generation cost.** Native release timings: 16×16 expert takes about
  0.11 s, 12×12 about 0.04 s, and 9×9 (including irregular) about 0.01 s.
  Wasm may be 2–3× slower. That is fine on the main thread. Show a
  "Generating…" state and yield one frame before generating so it paints.
  No web worker.
- **Generator API.** The frontend needs these, which already exist:
  `Board::new`, `generate`, `Difficulty::make_puzzle`, `get_cell`,
  `set_cell`, `clear_cell`, `set_note`, `clear_note`, `Cell::get_value`,
  `Cell::get_notes`, `RegionKind::index`, and `IrregularMap::generate`.
  Values are 0-indexed internally. Display is 1-based for sizes up to 9,
  and 0–F style for 12/16, matching the Bevy number grid and `Display`.
- **Persistence format.** `Board`'s `Display`/`FromStr` drops notes and
  only parses regular boards. So `dioxus-game` defines its own serde save
  struct from plain data: size, region map (`Vec<Vec<u8>>`), givens,
  current values, notes per cell, solution, difficulty, errors and
  elapsed time. It rebuilds a `Board` on load. If the saved data is
  missing or corrupt, start fresh silently.
- **Storage backends.** Web uses `localStorage` (via `web-sys`, or
  `gloo-storage`, whichever is lighter). Desktop uses a JSON file in the
  platform data directory. Hide both behind one small module with `cfg`
  branches.
- **Dioxus version.** Use stable 0.7.x (0.7.10 at time of writing). Not
  0.8 alpha.

## Approaches considered

| Approach | Trade-off | Outcome |
|---|---|---|
| **Dioxus** | HTML/CSS layout and a small static wasm build. Desktop/mobile through the system webview from one codebase. Mobile tooling is the least mature part. | **Chosen.** Best fit for statically hosted, installable distribution. |
| Slint | Lightest native desktop, good Android support. Web renders to a canvas and is demo-grade, with a bigger wasm build. | Rejected. Works against the static-hosting goal. |
| Leptos + Tauri | Same web-first result, but desktop/mobile need a second toolchain (Tauri). | Rejected. More glue than Dioxus for the same outcome. |
| egui / iced | Light, but limited styling for later themes (egui) or weak mobile support (iced). | Dropped early. |

## Decided by the user

- Framework: Dioxus.
- Scope: playable (option B), not layout-only.
- Crate layout: rename `crates/game` to `crates/bevy-game`, and add a new
  crate for the lighter frontend.
- Randomness on wasm: a target-specific `getrandom` dependency with
  `wasm_js`.
- Process: a separate branch (`claude/game-gui-framework-y351oa`) and
  conventional commit titles on commits and the PR.

## Design

### Crates

- `crates/bevy-game/` (moved with `git mv`). The package is renamed from
  `sudoku-game` to `sudoku-bevy`. *(My call: two "game" packages would
  be ambiguous with `-p`.)*
- `crates/dioxus-game/`, package `sudoku-dioxus`. Features: `web`
  (default) and `desktop`, mapped to `dioxus/web` and `dioxus/desktop`.
  It includes a `Dioxus.toml` (or the 0.7 equivalent) and a PWA manifest
  plus a minimal service worker in its assets.
- `nurfile`: `nur game` becomes the Bevy recipe under its new package
  name. Add `nur web` (`dx serve`) and, if simple, `nur web-build`
  (`dx bundle --web`). Update README links.

### State (one `Signal<Game>` or a small store)

```
Game {
  board: Board,            // current
  givens: grid of bool,    // locked cells from the generated puzzle
  solution: Board,
  difficulty, errors, elapsed,
  selected: Option<Input>,  // Number(u8) | Erase
  notes_mode: bool,
  history: Vec<Move>,      // for Undo
}
Move = SetValue{coord, prev: Cell} | ToggleNote{coord, note} | Erase{coord, prev: Cell}
```

Undo pops one `Move` and restores the previous cell. Snapshots of the
whole cell are simplest. *(My call.)*

### Input rules

- The number buttons and Erase form one radio group (`selected:
  Option<Input>`, where `Input = Number(u8) | Erase`).
- With a number selected and Notes off, tapping an empty non-given cell
  sets the value.
- Tapping a cell that already has a value (given or player-entered) with
  any number, or in Notes mode, **changes nothing**. Neither the cell nor
  the selected input changes. If the number differs from the cell's
  value, the cell plays a short CSS "shake" to say "no". *(User
  decision.)* Clearing a value is done only with Erase. *(My call: a tap
  with the same number does nothing, without a shake, so a double-tap
  can't wipe a cell by accident.)*
- With Notes on, a tap toggles that note on an empty non-given cell.
- Erase is an input in the same radio group as the numbers *(user
  decision)*. While it is selected, tapping a non-given cell clears its
  value and notes. Tapping a given cell shakes it.
- Errors: a placed value that differs from the solution increments
  `errors` and gets an "error" class. It isn't blocked. Flagging is
  always on in v1; making it opt-in is a later setting. *(User decision.)*
- Tapping the selected input again deselects it. Later highlights of
  cells or notes related to the selected number will key off this state.
  The highlights themselves are not in v1. *(User decision.)*
- When every cell matches the solution, show a Solved overlay (time,
  errors, New game) and clear the save.
- The keyboard is optional for v1. If added: digits/hex select a number,
  `n` toggles notes, `Backspace` selects Erase, `Ctrl+Z` undoes.

### Board rendering

- A CSS grid with `--n` columns. Its size is
  `min(available width, available height)` minus the control area,
  using `aspect-ratio: 1`.
- Each cell is a `<button>` with inline custom properties: `--region-hue`
  and four border widths/alphas for the region edges. Edges between
  different regions (and the outer edge) are thick and opaque. Edges
  inside a region are thin and faint. This is the same logic as Bevy's
  `scene.rs`, moved into a pure function `cell_edges(board, coord)` that
  can be unit-tested.
- Region hues are spaced evenly round the color wheel and shuffled per
  game, as Bevy does. The hue order is stored in the save so colors are
  stable across reloads.
- Notes render as a mini grid inside the cell (√n × √n, or 3×4 / 4×4 for
  12 and 16).

### Layout

```
Portrait                      Landscape (LTR)
┌───────────────┐            ┌─────────────┬──┐
│    board      │            │             │1 │
│               │            │   board     │2 │
├───────────────┤            │             │… │
│1 2 3 … 9      │            │             │✎ │
│✎ ⌫ ↶          │            │             │⌫↶│
└───────────────┘            └─────────────┴──┘
```

- The container uses flex with a `flex-direction` set by
  `@media (orientation: portrait)`. *(My call: if 1.2 aspect parity with
  Bevy matters more, use `@media (min-aspect-ratio: 6/5)`.)* Use
  `margin-inline-start`/logical properties so RTL mirrors the order
  automatically.
- The number buttons wrap into as many rows or columns as needed for 12
  or 16 numbers. The Notes/Erase/Undo buttons follow the numbers in the
  same group.

### Testing

- Unit tests (native `cargo test -p sudoku-dioxus`, no browser):
  `cell_edges`, input rules on `Game` (set, replace, clear, notes, given
  lock, undo for each move type, solved detection), and the save
  round-trip, including an irregular board.
- A manual/Playwright smoke test on the `dx serve` web build in portrait
  and landscape viewports at 4×4, 9×9 irregular and 16×16, to check
  layout and that a move persists across reload.
- `cargo build -p sudoku-bevy` still builds after the rename.

## Left to the builder

- `Signal` vs. Dioxus 0.7 `Store` for game state.
- `gloo-storage` vs. raw `web-sys` for localStorage. Pick whichever is
  lighter.
- Exact CSS values (colors, sizes, font) and icons (text glyphs are fine).
- Service-worker caching strategy (cache-first for the static build is
  fine).
- Whether `nur web-build` is worth adding now.
