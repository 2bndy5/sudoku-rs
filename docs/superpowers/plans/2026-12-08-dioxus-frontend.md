# Dioxus Frontend Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Rename the Bevy crate to `crates/bevy-game`. Add `crates/dioxus-game`, a
playable, statically hostable (PWA) Sudoku frontend built with Dioxus.

**Architecture:** The game logic is a pure-Rust `Game` model, unit-tested natively.
It has its own per-cell player state. `sudoku_gen::Board` is used only for generation,
the solution, and the region layout. The Dioxus UI is a thin layer of components over
one `Signal<AppState>`. All layout and orientation switching is in CSS. Saving goes
through one module with `cfg` branches: `localStorage` on wasm, a JSON file on desktop.

**Tech Stack:** Rust 2024, `dioxus` 0.7.x (`web` default, `desktop` optional),
`dioxus-cli` (`dx`) 0.7.x, `serde`/`serde_json`, `web-time`, `getrandom` 0.4 (`wasm_js`,
wasm only), `web-sys` (Storage), `gloo-timers` (wasm) / `tokio` time (desktop), and `dirs`
(desktop).

**Spec:** `docs/superpowers/specs/2026-12-08-dioxus-frontend-design.md`

## Global Constraints

- Branch: `claude/game-gui-framework-y351oa`. Every commit title is a conventional commit
  (`feat(dioxus-game): …`, `refactor: …`, `docs: …`, `test: …`, `chore: …`).
- Package names: `sudoku-bevy` (in `crates/bevy-game`) and `sudoku-dioxus` (in `crates/dioxus-game`).
- Dioxus: stable 0.7.x, not 0.8 alpha. Install `dx` with `cargo install dioxus-cli@0.7 --locked`
  (no `cargo-binstall` here). Add the wasm target with `rustup target add wasm32-unknown-unknown`.
- `getrandom` `wasm_js` goes **only** in `sudoku-dioxus`, as
  `[target.'cfg(all(target_arch = "wasm32", target_os = "unknown"))'.dependencies] getrandom = { version = "0.4", features = ["wasm_js"] }`.
  Never put it in `sudoku-gen`. (`getrandom` 0.3 in the lock file comes only from Bevy/winit,
  so ignore it.)
- Board sizes: 4, 6, 9, 12, 16. Irregular regions only when `max_cells <= 9`.
- Value labels: for `max_cells <= 9`, the label is `value + 1` (`"1"`..`"9"`). For 12 and 16,
  it is the uppercase hex digit of `value` (`"0"`..`"B"` / `"0"`..`"F"`). Internally, values
  are 0-indexed.
- Input rules (spec, "Input rules"):
  - Numbers and Erase form one radio group (`Option<Input>`). Re-selecting the active input
    deselects it.
  - With a number selected and Notes off, a tap on an empty non-given cell sets the value.
  - A tap on a filled cell with a different number, or with Notes on, **shakes** the cell
    and changes nothing.
  - A tap on a filled cell with the same number does nothing and doesn't shake.
  - Notes on: a tap toggles that note on an empty non-given cell.
  - Erase: a tap clears a non-given cell's value and notes. On a given cell it shakes.
  - Wrong values are allowed. They increment `errors` and are flagged.
  - When solved, show the overlay and delete the save.
- Orientation: CSS only, with `@media (orientation: portrait)` and landscape. Use logical
  properties (`inline`/`block`) so RTL mirrors. No Rust resize listeners.
- Region borders: an edge between different regions (or the outer edge) is thick and opaque.
  An edge inside a region is thin and faint. Region hues are spaced evenly over 360° and
  shuffled per game, and the hue order is saved.
- No Hint/Check, Settings/About, highlights, or themes in v1.

## Review Focus

1. **A narrow phone with a big board** (320×568 portrait, 16×16). All 16 numbers plus
   Notes, Erase and Undo stay visible without horizontal scrolling, and the board stays
   square. Pinned by the Playwright check in Task 7.
2. **Bad or unavailable storage** (corrupt JSON, a save from another schema, `localStorage`
   throwing in private mode). The app starts on Home with no Continue button, and doesn't
   panic. Pinned by `load_rejects_garbage` and `load_rejects_mismatched_dims` in Task 5.
3. **Double-tapping "Start"** while a puzzle is generating. Only one generation runs, and the
   app ends on Playing. Pinned by `start_generation_is_idempotent` in Task 7.
4. **Hex labels on 12/16 boards** must agree between the number buttons, the cell values and
   the notes. Pinned by `value_label_*` tests in Task 3, with all three call sites using
   `value_label`.
5. **Undo across a Notes toggle or after solving.** The Notes toggle isn't a move, so Undo
   skips it. After solving, Undo is disabled. Pinned by `undo_ignores_mode_changes` and
   `no_moves_after_solved` in Task 3.

---

## File Structure

```
crates/bevy-game/                  (moved from crates/game, package sudoku-bevy)
crates/dioxus-game/
  Cargo.toml                       features, target-specific deps
  Dioxus.toml                      dx config (app name, web title, asset dir)
  README.md                        how to run/serve/bundle
  index.html                       only if needed for manifest link + SW registration
  assets/main.css                  all styling; layout + orientation + shake
  assets/manifest.webmanifest      PWA manifest
  assets/sw.js                     cache-first service worker
  assets/icon-192.png              copy of branding/sudo-ku.png
  src/main.rs                      launch, App, screen routing
  src/game.rs                      Game model, input rules, undo, labels (pure, tested)
  src/generate.rs                  NewGameOptions -> Game (pure, tested)
  src/edges.rs                     cell_edges + region hues (pure, tested)
  src/save.rs                      SaveData serde + storage backends (tested)
  src/platform.rs                  next_frame() async yield, cfg-split
  src/ui/mod.rs                    AppState, Screen, context helpers
  src/ui/board.rs                  Board + Cell components
  src/ui/controls.rs               Number/Notes/Erase/Undo group
  src/ui/play.rs                   Playing screen layout + Solved overlay
  src/ui/menus.rs                  Home + NewGame + Generating screens
```

---

### Task 1: Rename the Bevy crate

**Files:**
- Move: `crates/game` → `crates/bevy-game` (`git mv`)
- Modify: `crates/bevy-game/Cargo.toml` (`name = "sudoku-bevy"`), `crates/bevy-game/README.md`
  (`cargo run -p sudoku-bevy`), `nurfile` (`nur game` → `-p sudoku-bevy`), root `README.md`
  (any `crates/game` links), `cspell.config.yml` if it lists paths.

**Interfaces:** Produces the package `sudoku-bevy`. Nothing else changes.

- [ ] **Step 1:** Run `git mv crates/game crates/bevy-game`, then make the edits above.
  Run `grep -rn "crates/game\b\|sudoku-game" --exclude-dir=target .` and fix every hit
  outside `Cargo.lock`.
- [ ] **Step 2:** Run `cargo check -p sudoku-bevy`. Expected: it finishes without errors,
  and `Cargo.lock` now lists `sudoku-bevy`.
- [ ] **Step 3:** Commit with the title `refactor: rename game crate to bevy-game (sudoku-bevy)`.

---

### Task 2: Scaffold `sudoku-dioxus` that builds for web and desktop

**Files:**
- Create: `crates/dioxus-game/Cargo.toml`, `Dioxus.toml`, `README.md`, `src/main.rs`,
  `src/platform.rs`, `assets/main.css` (empty placeholder)
- Modify: `nurfile` (add `nur web` → `dx serve -p sudoku-dioxus --platform web`, plus
  `nur web-build` → `dx bundle -p sudoku-dioxus --platform web --release`), root `README.md`
  (mention both frontends)

**Interfaces:**
- Produces: features `default = ["web"]`, `web = ["dioxus/web"]`, `desktop = ["dioxus/desktop"]`.
- Produces: `pub async fn next_frame()` in `platform.rs`. On wasm it is
  `gloo_timers::future::TimeoutFuture::new(16).await`; otherwise it is
  `tokio::time::sleep(Duration::from_millis(16)).await`.
- Dependencies: `sudoku-gen = { path = "../generator" }`, `dioxus = { version = "0.7", default-features = false, features = ["launch", "macro", "html", "signals", "hooks", "logger", "asset", "document"] }` (adjust to the smallest set that compiles; `devtools` is optional), `serde` (`derive`), `serde_json`, `web-time`.
  The wasm target also gets `getrandom` (see Global Constraints), `gloo-timers` (`futures`)
  and `web-sys` (`Window`, `Storage`). Other targets get `tokio` (`time`) and `dirs`.

- [ ] **Step 1:** Write `main.rs` so it launches an `App` that renders
  `<h1>Sudoku</h1>` and links `asset!("/assets/main.css")` via `document::Stylesheet`.
- [ ] **Step 2:** Run `cargo check -p sudoku-dioxus` and
  `cargo check -p sudoku-dioxus --target wasm32-unknown-unknown`. Expected: both pass.
  If the wasm check reports a missing getrandom backend, that confirms the target dep is
  wired wrong; fix it. Add a `.cargo/config.toml` `getrandom_backend` cfg only if the
  build or a runtime panic asks for it.
- [ ] **Step 3:** Run `cargo check -p sudoku-dioxus --no-default-features --features desktop`.
  Expected: it passes. If system webkit headers are missing in this container, note that
  in the README and move on, because the web build is the gate.
- [ ] **Step 4:** Run `dx build -p sudoku-dioxus --platform web` and serve the output folder
  with `python3 -m http.server`. Load it in Playwright. Expected: the page shows "Sudoku"
  and the console has no errors.
- [ ] **Step 5:** Commit with the title `feat(dioxus-game): scaffold Dioxus crate with web and desktop targets`.

---

### Task 3: Game model and input rules

**Files:**
- Create: `crates/dioxus-game/src/game.rs` (tests in a `#[cfg(test)] mod tests` at the bottom)

**Interfaces:**
- Produces:
  ```rust
  #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Input { Number(u8), Erase }
  #[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
  pub struct PlayerCell { pub value: Option<u8>, pub notes: sudoku_gen::Notes, pub given: bool, pub wrong: bool }
  #[derive(Clone, Debug)] pub struct Move { pub coord: Coord, pub prev: PlayerCell }
  #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum TapOutcome { Changed, Rejected, Ignored }
  #[derive(Clone, Debug)] pub struct Game {
      pub size: BoardSize, pub kind: RegionKind, pub cells: Vec<Vec<PlayerCell>>,
      pub solution: Board, pub difficulty: Difficulty, pub errors: u32,
      pub elapsed_secs: u64, pub region_hues: Vec<u16>,
      pub selected: Option<Input>, pub notes_mode: bool, pub history: Vec<Move>,
  }
  impl Game {
      pub fn from_puzzle(puzzle: &Board, solution: Board, difficulty: Difficulty, region_hues: Vec<u16>) -> Self;
      pub fn max_cells(&self) -> u8;
      pub fn select(&mut self, input: Input);          // toggles: same input again -> None
      pub fn toggle_notes(&mut self);
      pub fn tap(&mut self, coord: Coord) -> TapOutcome;
      pub fn undo(&mut self) -> bool;                  // false when nothing to undo or solved
      pub fn is_solved(&self) -> bool;
      pub fn region_of(&self, coord: Coord) -> u8;
  }
  pub fn value_label(value: u8, max_cells: u8) -> String;
  ```
- Why the model doesn't use `Board` for player state: `Board::set_cell` strips peer notes,
  and `clear_cell` refills solver candidates. Both would corrupt the player's own pencil
  marks.
- `from_puzzle`: a `Cell::Value(v)` becomes `{ value: Some(v), given: true }`, and a
  `Cell::Notes(_)` becomes an empty cell with **empty** notes. Solver candidates aren't
  copied.
- `tap` with `selected == None` returns `Ignored`. When it returns `Changed`, it pushes
  `Move { coord, prev }`. Placing a value clears that cell's notes. `wrong` is true when the
  value is not equal to the solution's value at that cell, and every wrong placement adds 1
  to `errors`.
- When `is_solved()` is true, `tap` and `undo` do nothing (`Ignored` / `false`).

Test fixture: `fn tiny() -> Game` builds a 4×4 regular game from a known solution string
`"1234341221434321"` (parse with `Board::from_str`). Copy it, clear
`(0,0)`, `(1,1)`, `(2,2)` and `(3,3)` with `clear_cell`, and use that as the puzzle.
Use hues `vec![0, 90, 180, 270]`.

- [ ] **Step 1: Write the failing tests.**
  - `value_label_small`: `value_label(0, 9) == "1"`, `value_label(8, 9) == "9"`, `value_label(3, 4) == "4"`.
  - `value_label_hex`: `value_label(0, 12) == "0"`, `value_label(11, 12) == "B"`, `value_label(15, 16) == "F"`.
  - `from_puzzle_marks_givens_and_no_notes`: in `tiny()`, `(0,1)` is given with
    `Some(1)` (0-indexed "2"), `(0,0)` is not given, `value == None`, and `notes.is_empty()`.
  - `select_toggles`: `select(Number(2))` gives `selected == Some(Number(2))`. Selecting it
    again gives `None`. Then `select(Erase)` gives `Some(Erase)`.
  - `tap_without_selection_is_ignored`.
  - `tap_sets_value_on_empty_cell`: select `Number(0)` and tap `(0,0)`. The result is
    `Changed`, the value is `Some(0)`, `wrong == false`, and `errors == 0`.
  - `wrong_value_is_flagged_and_counted`: select `Number(1)` and tap `(0,0)`. The result is
    `Changed`, `wrong == true`, and `errors == 1`.
  - `tap_filled_cell_with_other_number_rejects`: after setting `(0,0)`, select `Number(2)`
    and tap `(0,0)`. The result is `Rejected` and the cell and `selected` are unchanged.
    Tapping a given cell with a different number also gives `Rejected`.
  - `tap_filled_cell_with_same_number_is_ignored`: the result is `Ignored` and nothing changes.
  - `notes_toggle_on_empty_cell`: with `toggle_notes()` and `Number(2)`, tapping `(0,0)`
    twice gives `notes.contains(2)` and then `!notes.contains(2)`.
  - `notes_on_filled_cell_rejects`: the result is `Rejected`.
  - `erase_clears_value_and_notes_but_not_givens`: erase a player value and get `Changed`
    with an empty cell. Erasing a given cell gives `Rejected`. Erasing an empty cell with no
    notes gives `Ignored`.
  - `undo_restores_previous_cell`: undo after a set, after a note toggle, and after an erase.
    Each time the cell equals its earlier snapshot, and `undo()` on an empty history returns
    `false`. `errors` is **not** decremented, because errors count attempts.
  - `undo_ignores_mode_changes`: set a value, then `toggle_notes()`, then `undo()`. The value
    is removed and `notes_mode` is still `true`.
  - `solving_detects_and_freezes` (`no_moves_after_solved`): fill the four blanks correctly
    and `is_solved()` is true. After that, `tap` gives `Ignored` and `undo()` gives `false`.
- [ ] **Step 2:** Run `cargo test -p sudoku-dioxus game::`. Expected: it fails to compile
  because the items are undefined.
- [ ] **Step 3:** Implement the items in the Interfaces block. Add `mod game;` to `main.rs`.
- [ ] **Step 4:** Run `cargo test -p sudoku-dioxus game::`. Expected: all tests pass.
- [ ] **Step 5:** Commit with the title `feat(dioxus-game): add game model with number-first input rules`.

---

### Task 4: Generation and region edges

**Files:**
- Create: `crates/dioxus-game/src/generate.rs`, `crates/dioxus-game/src/edges.rs`

**Interfaces:**
- Consumes: `Game::from_puzzle` and `Game::region_of` (Task 3).
- Produces:
  ```rust
  #[derive(Clone, Copy, PartialEq, Eq, Debug)]
  pub struct NewGameOptions { pub size: u8, pub irregular: bool, pub difficulty: Difficulty }
  pub fn generate_game(opts: NewGameOptions) -> Game;  // irregular forced false when size > 9
  pub fn region_hues(count: u8) -> Vec<u16>;           // evenly spaced over 360, shuffled
  #[derive(Clone, Copy, PartialEq, Eq, Debug)]
  pub struct Edges { pub top: bool, pub right: bool, pub bottom: bool, pub left: bool } // true = region boundary
  pub fn cell_edges(game: &Game, coord: Coord) -> Edges;
  ```
- `generate_game`: build the `RegionKind` (`Irregular { map: IrregularMap::generate(&size) }`,
  retrying on `Err`). Loop `Board::new` + `generate()` until it returns `true`. Then
  `difficulty.make_puzzle(&solution)`, and `Game::from_puzzle(.., region_hues(max_cells))`.
- `cell_edges`: an edge is `true` on the board's outer edge, or when the neighbor's
  `region_of` differs. This is the same rule as Bevy's `scene.rs`.

- [ ] **Step 1: Write the failing tests.**
  - `generates_every_size`: for size in `[4, 6, 9, 12, 16]` with `Easy`, check
    `max_cells() == size`, that every given equals the solution, that at least one cell is
    not given, and `region_hues.len() == size`.
  - `irregular_only_up_to_9`: `irregular: true` with size 9 gives a `RegionKind::Irregular`.
    With size 12 it gives `RegionKind::Regular`.
  - `region_hues_are_distinct_and_spaced`: sorting `region_hues(9)` gives
    `[0, 40, 80, …, 320]`.
  - `edges_regular_9`: `(0,0)` → top and left true, right false, bottom false. `(2,2)` →
    right true, bottom true. `(4,4)` → all false.
  - `edges_follow_irregular_map`: build a `Game` from a 4×4 board with
    `RegionKind::Irregular { map: IrregularMap::new(vec![vec![0,0,0,1], vec![0,2,1,1], vec![2,2,3,1], vec![2,3,3,3]]).unwrap() }`.
    Generate its solution with `Board::new(...).generate()`, and use that solution as the
    puzzle too. Then `(0,2)` → right true, bottom true. `(1,2)` → left true, top true.
    If `IrregularMap::new` rejects this map, use any map it accepts and assert against that map.
- [ ] **Step 2:** Run `cargo test -p sudoku-dioxus generate:: edges::`. Expected: compile failure.
- [ ] **Step 3:** Implement the items in the Interfaces block.
- [ ] **Step 4:** Run the same tests. Expected: they pass.
- [ ] **Step 5:** Commit with the title `feat(dioxus-game): add puzzle generation options and region edge detection`.

---

### Task 5: Save format and storage

**Files:**
- Create: `crates/dioxus-game/src/save.rs`

**Interfaces:**
- Consumes: `Game` and its fields (Task 3).
- Produces:
  ```rust
  #[derive(Serialize, Deserialize)] pub struct SaveData {
      pub version: u32,                    // 1
      pub size: u8, pub regions: Option<Vec<Vec<u8>>>,   // None = regular
      pub values: Vec<Vec<Option<u8>>>, pub notes: Vec<Vec<u16>>, pub given: Vec<Vec<bool>>,
      pub solution: Vec<Vec<u8>>, pub difficulty: String,
      pub errors: u32, pub elapsed_secs: u64, pub region_hues: Vec<u16>,
  }
  impl From<&Game> for SaveData;
  impl SaveData { pub fn into_game(self) -> Option<Game>; }  // None on any inconsistency
  pub fn to_json(game: &Game) -> String;
  pub fn from_json(s: &str) -> Option<Game>;
  pub fn load() -> Option<Game>;   // storage read + from_json; errors -> None
  pub fn store(game: &Game);       // best effort; errors logged, never panic
  pub fn clear();
  ```
- The solution is rebuilt with `Board::new(size, kind)` plus `set_cell` per value.
  Notes are saved via `Notes::bits` / `Notes::from_bits`. `wrong` is recomputed on load.
  History, `selected` and `notes_mode` aren't saved. *(Plan call: a reload starts with a
  clean undo stack.)*
- Storage key / file: on wasm, `localStorage["sudoku-rs.save"]`. On desktop,
  `dirs::data_dir()/sudoku-rs/dioxus-save.json`.

- [ ] **Step 1: Write the failing tests.**
  - `round_trip_regular`: take `generate_game` 9×9 Easy. Set one player value, one note and
    one wrong value. Then `from_json(&to_json(&g))` matches on cells, errors, hues, solution
    values and region index per cell.
  - `round_trip_irregular`: the same for a 6×6 irregular game. `region_of` must match on
    every cell.
  - `load_rejects_garbage`: `from_json("not json")`, `from_json("{}")` and a JSON with
    `version: 2` all give `None`.
  - `load_rejects_mismatched_dims`: a valid save with one `values` row removed gives `None`.
- [ ] **Step 2:** Run `cargo test -p sudoku-dioxus save::`. Expected: compile failure.
- [ ] **Step 3:** Implement the items in the Interfaces block. `load`, `store` and `clear` use
  `cfg(target_arch = "wasm32")` for `web_sys::window()?.local_storage().ok()??`, and the
  desktop `std::fs` path otherwise.
- [ ] **Step 4:** Run the same tests and then `cargo check -p sudoku-dioxus --target wasm32-unknown-unknown`.
  Expected: both pass.
- [ ] **Step 5:** Commit with the title `feat(dioxus-game): persist games to localStorage or a data file`.

---

### Task 6: Playing screen — board, controls, responsive layout, shake

**Files:**
- Create: `src/ui/mod.rs`, `src/ui/board.rs`, `src/ui/controls.rs`, `src/ui/play.rs`
- Modify: `src/main.rs` (temporarily render `Play` with `save::load().unwrap_or_else(|| generate_game(9×9 Easy))`, so the reload check in Step 4 sees the saved game), `assets/main.css`

**Interfaces:**
- Consumes: `Game`, `Input`, `TapOutcome`, `value_label` (Task 3), `cell_edges` (Task 4),
  `save::store` and `save::clear` (Task 5).
- Produces (in `ui/mod.rs`):
  ```rust
  #[derive(Clone, PartialEq)] pub enum Screen { Home, NewGame, Generating(NewGameOptions), Playing, Solved }
  #[derive(Clone)] pub struct AppState { pub screen: Screen, pub game: Option<Game>, pub shake: Option<(Coord, u32)>, pub has_save: bool }
  pub fn use_app() -> Signal<AppState>;   // use_context
  ```
  plus components `Play`, `BoardView`, `Controls`.
- Shake: when `tap` returns `Rejected`, set `shake = Some((coord, nonce + 1))`. The cell's
  `key` includes the nonce, so it remounts and the `.shake` CSS animation (about 300 ms,
  translateX ±4px) restarts.
- After each `Changed` tap or successful undo, call `save::store`. If `is_solved()`, call
  `save::clear()` and set `screen = Solved`.
- Elapsed time: keep a `web_time::Instant` session start in a `use_hook`. When storing,
  write `elapsed_secs = loaded + session.elapsed()`.
- Markup and CSS hooks:
  - `.play` (the flex container) holds `.board` and `.controls`.
  - `.board` uses `display: grid` and `--n: {max}`, and contains `<button class="cell">`.
  - Each cell carries the classes `given`, `wrong` and `shake`, plus `edge-t`/`edge-r`/`edge-b`/`edge-l`
    from `cell_edges`. Its style is `--hue: {region_hues[region]}`.
  - Notes render as a `.notes` grid of `value_label` spans, with `--cols` = 2 for 4×4,
    3 for 6/9, and 4 for 12/16.
  - `.controls` holds `.numbers` (radio `<button aria-pressed>`) and `.actions` (Notes as a
    toggle with `aria-pressed`, Erase as part of the radio group, and Undo, disabled when
    `history` is empty).
- CSS:
  - Portrait: `.play { flex-direction: column }`, and `.controls` wraps into rows under the board.
  - Landscape: `.play { flex-direction: row }`, and `.controls` becomes a column (wrapping
    into extra columns for 12/16) after the board in inline order.
  - Size the board with `width: min(100vw - pad, 100vh - controls - pad)` per orientation
    (use `dvh`/`dvw` with a `vh` fallback) and `aspect-ratio: 1`.
  - Thick edge: about `3px` with an opaque `hsl(var(--hue) 50% 50%)`. Thin edge: `1px` at
    about 35% alpha. The cell background is the hue at about 15% alpha. The page background
    is dark, like Bevy (`#1a1a1a`).

- [ ] **Step 1:** Implement the components and CSS as specified.
- [ ] **Step 2:** Run `cargo test -p sudoku-dioxus`. Expected: the earlier tests still pass.
- [ ] **Step 3:** Run `dx serve -p sudoku-dioxus --platform web` (or build and serve
  statically). Use Playwright to take screenshots at 390×844 (portrait) and 844×390
  (landscape) into the scratchpad. Expected: controls sit under the board in portrait and
  to the right in landscape, and region boundaries are visibly thicker than internal lines.
- [ ] **Step 4:** Use Playwright to click number "5", then an empty cell, and confirm its
  text is "5". Then click "6" and the same cell, and confirm it gains `.shake` and still
  reads "5". Finally reload, and confirm the cell still reads "5" (the save works).
- [ ] **Step 5:** Commit with the title `feat(dioxus-game): playable board with responsive controls`.

---

### Task 7: Menus, generation flow, solved overlay, PWA

**Files:**
- Create: `src/ui/menus.rs`, `assets/manifest.webmanifest`, `assets/sw.js`, `assets/icon-192.png`
  (copy of `branding/sudo-ku.png`, which is 192×192), and `index.html` if `dx` needs it to
  inject `<link rel="manifest">` and the SW registration script
- Modify: `src/main.rs` (route on `Screen`), `src/ui/mod.rs`, `src/ui/play.rs` (Solved overlay), `assets/main.css`

**Interfaces:**
- Consumes: `generate_game`, `NewGameOptions` (Task 4), `save::load` (Task 5), `next_frame` (Task 2).
- Produces:
  ```rust
  impl AppState { pub fn start_generation(&mut self, opts: NewGameOptions) -> bool; } // false if already Generating
  ```
  plus components `Home`, `NewGameMenu` and `Generating`.
- Home: shows "Continue" only when `save::load()` returned `Some` at startup (cache it in
  `AppState.game`), and "New game".
- NewGameMenu has:
  - size buttons 4/6/9/12/16 (default 9)
  - a "Jigsaw regions" checkbox, disabled and unchecked when size > 9
  - difficulty Easy/Medium/Hard/Expert (default Easy)
  - Start and Back buttons
- Start calls `start_generation`. Only on `true`, it spawns
  `async { next_frame().await; let g = generate_game(opts); … screen = Playing }`.
- Solved overlay: "Solved!", the time as `m:ss`, the error count, and "New game" (goes to NewGameMenu).
- PWA:
  - The manifest has `name` "Sudoku", `display` "standalone", a dark theme/background color,
    and the 192 icon.
  - `sw.js` precaches the built files on install (the list can be generated or just
    `["./", "./index.html"]` plus runtime cache-first for same-origin GETs).
  - The manifest and service worker resolve correctly when served from a sub-path. Use
    relative URLs.

- [ ] **Step 1: Write the failing test** `start_generation_is_idempotent` in `ui/mod.rs`.
  The first call returns `true` and sets `screen = Generating(opts)`. A second call returns
  `false` and leaves the screen unchanged.
- [ ] **Step 2:** Run `cargo test -p sudoku-dioxus ui::`. Expected: compile failure.
- [ ] **Step 3:** Implement the screens, routing, overlay and PWA files as specified.
- [ ] **Step 4:** Run `cargo test -p sudoku-dioxus`. Expected: all tests pass.
- [ ] **Step 5:** Run `dx bundle -p sudoku-dioxus --platform web --release`, serve the output
  folder statically, and drive it with Playwright:
  1. Go through Home → New game → 16 → Expert → Start. Expected: the board shows 16×16.
  2. At a 320×568 viewport, take a screenshot. Expected:
     `document.documentElement.scrollWidth <= 320`, all 19 control buttons are inside the
     viewport (check with `boundingBox`), and the board width equals its height ±1px.
  3. Go through New game → 9 → Jigsaw → Start. Expected: thick borders follow non-rectangular
     regions (check by screenshot).
  4. Fetch `manifest.webmanifest` and `sw.js`. Expected: both return 200, and
     `navigator.serviceWorker.getRegistration()` resolves non-null after load.
  5. Report the size of the `.wasm` file, gzipped (`gzip -c *.wasm | wc -c`), in the final
     summary.
- [ ] **Step 6:** Commit with the title `feat(dioxus-game): add menus, solved overlay and PWA install support`.

---

### Task 8: Final checks

- [ ] **Step 1:** Run `cargo fmt --all --check`, then
  `cargo clippy -p sudoku-dioxus --all-targets -- -D warnings`, then
  `cargo test --workspace --exclude sudoku-bevy`. Then run
  `cargo check -p sudoku-bevy` (the build alone, since a Bevy test run is slow). Expected:
  each one passes.
- [ ] **Step 2:** Update `crates/dioxus-game/README.md` with the `dx` install steps,
  `nur web`, `nur web-build`, where the static output lands, and the desktop feature.
- [ ] **Step 3:** Commit any fixes with the title `chore(dioxus-game): lint fixes and README`,
  then push to `origin claude/game-gui-framework-y351oa`.
