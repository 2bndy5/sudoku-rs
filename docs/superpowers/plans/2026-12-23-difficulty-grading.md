# Difficulty Grading Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make each difficulty level honest. Puzzles are graded by the techniques a person needs, step by step, and dug so that each level meets its ceiling, its floor, and (Easy) a flow rule.

**Architecture:** A new `grade` module in `sudoku-gen` holds a technique catalog. Each technique has a tier and a non-mutating `find` that returns the deductions it could make. A traced solver applies one deduction at a time, always from the easiest technique that has one, and records a `Trace`. `Difficulty::try_make_puzzle` digs a solution, keeping only removals whose bounded trace stays within the level's rules, then checks the floor. A fixed table says which levels each board size supports, and the CLI and the Dioxus New game screen use it.

**Tech Stack:** Rust 2024 workspace; `sudoku-gen` (generator), `sudoku-dioxus` (Dioxus 0.7 UI), `rand` 0.10. Tests: `cargo test` / `cargo nextest`.

**Spec:** `docs/superpowers/specs/2026-12-23-difficulty-grading-design.md`

## Global Constraints

- Ladder:
  - Easy = hidden singles only (box, row, column).
  - Medium = naked single, naked pair, pointing.
  - Hard = claiming, hidden pairs/triples, X-Wing.
  - Expert = Y-Wing.
- Ceiling: no technique above the level's tier is needed. Floor: at least one step uses a technique of the level's own tier. Easy has no floor beyond being solved.
- Flow (Easy only): every step has at least `min(flow_threshold(size), empty cells at that step)` Easy moves available.
- Never decide the level from clue counts. The existing 21% minimum-clue safety net stays.
- `Difficulty::make_puzzle(&Board) -> Board` keeps its signature for existing callers (CLI, Bevy, Dioxus).
- The existing `Strategy` impls stay. `Board::solve` uses them. The grader sits beside them.
- No `println!` in library code.
- Unsupported size × level combinations are refused, never silently downgraded.
- The Bevy frontend only generates 9×9 regular puzzles and keeps calling `make_puzzle`. It needs no change as long as every level is supported at 9×9 regular.
- Conventional-commit titles. Work on branch `claude/game-gui-framework-y351oa`.

## Review Focus

1. **Jigsaw regions.** Box singles, pointing and claiming must use the board's actual region members, not 3×3 boxes. Expected: they work on irregular 9×9 maps. (Task 2 `pointing_on_irregular_map`; Task 5 jigsaw generation test.)
2. **Non-progress loops.** A technique that returns a deduction which changes nothing would make the traced solver loop forever. Expected: `find` returns only deductions that change the board, and grading a hopeless board stops as "not solved". (Task 1 `grade_reports_stuck_on_empty_board`.)
3. **16×16 Easy generation time.** That's the most cells and the slowest dig. Expected: it finishes within the app's tolerance. (Task 6 timing test.)
4. **Changing size after picking a level.** For example, Expert picked, then 4×4 chosen. Expected: the selection moves to the hardest supported level, and Start is never enabled for an unsupported combination. (Task 8 `clamp_difficulty_*`.)
5. **CLI asked for an unsupported combination.** Expected: a clear error listing the supported levels, not a panic. (Task 7 `unsupported_levels_message`.)

---

## File Structure

- Create `crates/generator/src/grade/mod.rs`: `Technique`, `Deduction`, `Step`, `Trace`, `grade`, `grade_within`, `flow_threshold`, and the shared `units(board)` helper.
- Create `crates/generator/src/grade/singles.rs`: box/line hidden singles and naked singles.
- Create `crates/generator/src/grade/subsets.rs`: naked pairs, hidden pairs/triples.
- Create `crates/generator/src/grade/intersections.rs`: pointing and claiming.
- Create `crates/generator/src/grade/wings.rs`: X-Wing and Y-Wing finds.
- Modify `crates/generator/src/lib.rs`: `mod grade; pub use grade::{Technique, Deduction, Step, Trace, grade, grade_within, flow_threshold};`.
- Modify `crates/generator/src/solve/difficulty.rs`:
  - new `make_puzzle`, `try_make_puzzle` and `supported`;
  - remove `assess` and the debug print;
  - move the X-Wing/Y-Wing tier tests to `grade`.
- Modify `crates/generator/src/main.rs`: refuse unsupported combinations; print the puzzle's grade.
- Modify `crates/dioxus-game/src/generate.rs` and `crates/dioxus-game/src/ui/menus.rs`: use `try_make_puzzle`; disable unsupported levels.

---

### Task 1: Grading core and Easy techniques

**Files:**
- Create: `crates/generator/src/grade/mod.rs`, `crates/generator/src/grade/singles.rs`
- Modify: `crates/generator/src/lib.rs`

**Interfaces:**
- Produces:
  ```rust
  #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
  pub enum Technique { BoxHiddenSingle, LineHiddenSingle, NakedSingle, NakedPair, Pointing, Claiming, HiddenSet, XWing, YWing }
  impl Technique {
      pub const ALL: [Technique; 9];          // in solving order, easiest first (declaration order)
      pub fn tier(self) -> Difficulty;
      pub fn find(self, board: &Board) -> Vec<Deduction>;
  }
  #[derive(Debug, Clone, PartialEq, Eq)]
  pub enum Deduction { Place { coord: Coord, value: u8 }, Eliminate(Vec<(Coord, u8)>) }
  #[derive(Debug, Clone, Copy, PartialEq, Eq)]
  pub struct Step { pub technique: Technique, pub easy_moves: usize, pub empty_cells: usize }
  #[derive(Debug, Clone, Default, PartialEq, Eq)]
  pub struct Trace { pub steps: Vec<Step>, pub solved: bool }
  impl Trace {
      pub fn hardest(&self) -> Option<Difficulty>;   // max tier over steps
      pub fn needs(&self, tier: Difficulty) -> bool; // Easy: solved; else any step of that tier
  }
  pub fn grade(puzzle: &Board) -> Trace;
  pub fn grade_within(puzzle: &Board, ceiling: Difficulty, min_easy_moves: usize) -> Option<Trace>;
  pub fn flow_threshold(size: &BoardSize) -> usize; // X4 2, X6 2, X9 3, X12 4, X16 5
  pub(crate) fn units(board: &Board) -> Vec<Vec<Coord>>; // rows, columns, then regions (RegionKind::members)
  ```
- Rules:
  - Grading starts from candidates computed from the puzzle's values only, as `Board::from_str(&String::from(puzzle))` gives.
  - At each step, `easy_moves` is the number of distinct cells placed by `BoxHiddenSingle` ∪ `LineHiddenSingle` finds.
  - Then the first technique in `ALL` with a non-empty `find` applies its **first** deduction: `Place` uses `Board::set_cell`; `Eliminate` removes notes from `grid`.
  - `grade_within` returns `None` as soon as one of these happens:
    - the needed technique's tier is above `ceiling`;
    - no technique applies before the board is solved;
    - `easy_moves < min(min_easy_moves, empty_cells)`.
  - `grade` never returns early; it reports `solved: false` when stuck.
  - Every `find` returns only deductions that change the board.

- [ ] **Step 1: Write failing tests in `grade/mod.rs`**

```rust
#[test] fn box_hidden_single_found() // a 9×9 where value 0 fits only (1,1) in region 0 (block it via rows/cols): BoxHiddenSingle.find contains Place{coord:(1,1),value:0}
#[test] fn line_hidden_single_found() // row 0 where value 4 fits only (0,7): LineHiddenSingle.find contains Place{(0,7),4}
#[test] fn grade_solves_a_singles_puzzle() // a known easy 9×9 string: grade(..).solved && hardest()==Some(Easy)
#[test] fn grade_reports_stuck_on_empty_board() // Board::new(X9, Regular): !grade(..).solved and grade_within(.., Expert, 0).is_none()
#[test] fn grade_within_enforces_flow() // same easy puzzle: grade_within(p, Easy, 82).is_none(); grade_within(p, Easy, 1).is_some()
#[test] fn flow_threshold_scales() // [X4,X6,X9,X12,X16] -> [2,2,3,4,5]
```

- [ ] **Step 2: Run to verify they fail**

Run: `cargo test -p sudoku-gen grade::`
Expected: compile errors (module missing).

- [ ] **Step 3: Implement the types, `units`, `grade`, `grade_within` and `flow_threshold` in `grade/mod.rs`. Implement `BoxHiddenSingle`/`LineHiddenSingle` finds in `singles.rs`. Other techniques' `find` returns `vec![]` for now.**

A hidden single: within one unit, a value not yet placed has exactly one cell holding it as a note. Dedupe identical placements within a find.

- [ ] **Step 4: Run to verify they pass**

Run: `cargo test -p sudoku-gen grade::`
Expected: PASS.

- [ ] **Step 5: Commit**

`git commit -m "feat(generator): add a traced, step-by-step grader with hidden singles"`

---

### Task 2: Medium techniques

**Files:**
- Modify: `crates/generator/src/grade/singles.rs` (naked single)
- Create: `crates/generator/src/grade/subsets.rs` (naked pair), `crates/generator/src/grade/intersections.rs` (pointing)

**Interfaces:**
- Consumes: `Technique`, `Deduction`, `units` (Task 1).
- Produces: `find` for `NakedSingle` (a cell with exactly one note), `NakedPair` (two cells in a unit with the same two notes: eliminate both values from the unit's other cells) and `Pointing` (a value's candidates in a region all lie on one row/column: eliminate it from that line outside the region).

- [ ] **Step 1: Write failing tests**

```rust
#[test] fn naked_single_found()   // cell (4,4) notes {6}: Place{(4,4),6}
#[test] fn naked_pair_eliminates() // row 2: (2,0),(2,1) notes {1,5}; (2,5) has 1 -> Eliminate contains ((2,5),1)
#[test] fn pointing_eliminates()  // region 0's 3s only in row 0 -> Eliminate contains ((0,5),3)
#[test] fn pointing_on_irregular_map() // same idea with an IrregularMap region spanning one row
#[test] fn naked_single_is_medium() // Technique::NakedSingle.tier()==Medium
```

- [ ] **Step 2: Run to verify they fail**

Run: `cargo test -p sudoku-gen grade::`
Expected: the new tests FAIL (empty finds).

- [ ] **Step 3: Implement the three finds.**

- [ ] **Step 4: Run to verify they pass**

Run: `cargo test -p sudoku-gen grade::`
Expected: PASS.

- [ ] **Step 5: Commit**

`git commit -m "feat(generator): grade naked singles, naked pairs and pointing as Medium"`

---

### Task 3: Hard and Expert techniques

**Files:**
- Modify: `crates/generator/src/grade/subsets.rs` (hidden sets), `crates/generator/src/grade/intersections.rs` (claiming)
- Create: `crates/generator/src/grade/wings.rs`
- Modify: `crates/generator/src/solve/difficulty.rs` (move `x_wing_board`/`y_wing_board` tests here as grade tests; remove `Difficulty::assess`)

**Interfaces:**
- Produces: `find` for:
  - `Claiming`: a value's candidates in a row/column all lie in one region; eliminate it from the rest of that region.
  - `HiddenSet`: hidden pairs and triples in any unit; eliminate the other notes from those cells.
  - `XWing`: same logic as `solve::strategy::x_wing`, returning eliminations without mutating.
  - `YWing`: same logic as `solve::strategy::y_wing`, returning eliminations without mutating.

- [ ] **Step 1: Write failing tests**

```rust
#[test] fn claiming_eliminates()   // row 0's 7s only in region 1 -> Eliminate contains a 7 in region 1 off row 0
#[test] fn hidden_pair_eliminates() // in row 3, values 2 and 8 only in (3,1),(3,6) which also hold 4 -> Eliminate contains ((3,1),4)
#[test] fn x_wing_is_hard()        // x_wing_board(): XWing.find eliminates ((0,2),0); no technique below Hard eliminates it
#[test] fn y_wing_is_expert()      // y_wing_board(): YWing.find eliminates ((5,5),3)
#[test] fn tiers_match_ladder()    // tier() for all 9 techniques matches Global Constraints
```

- [ ] **Step 2: Run to verify they fail**

Run: `cargo test -p sudoku-gen grade::`
Expected: the new tests FAIL.

- [ ] **Step 3: Implement the finds; delete `Difficulty::assess` and its old tests.**

- [ ] **Step 4: Run to verify they pass**

Run: `cargo test -p sudoku-gen`
Expected: PASS (the old `*_puzzle` tests still use `assess` until Task 4, so point them at `grade` here: `assert!(grade(&puzzle).solved)`).

- [ ] **Step 5: Commit**

`git commit -m "feat(generator): grade claiming, hidden sets, X-Wing and Y-Wing"`

---

### Task 4: Dig toward the target

**Files:**
- Modify: `crates/generator/src/solve/difficulty.rs`

**Interfaces:**
- Consumes: `grade`, `grade_within`, `flow_threshold`, `Trace::needs` (Task 1).
- Produces:
  ```rust
  impl Difficulty {
      pub const DIG_ATTEMPTS: usize = 4;
      pub fn try_make_puzzle(&self, solution: &Board) -> Option<Board>;
      pub fn make_puzzle(&self, solution: &Board) -> Board; // loops try_make_puzzle on the same solution
  }
  ```
- Rules:
  - Each attempt shuffles the cells and keeps clearing a cell only if `grade_within(&candidate, *self, if Easy { flow_threshold(size) } else { 0 })` is `Some`. It stops when a full pass removes nothing.
  - An attempt succeeds when `grade(&puzzle).needs(*self)`.
  - After `DIG_ATTEMPTS` misses, `try_make_puzzle` returns `None`.
  - Keep the 21% clue floor; delete the debug `println!`.

- [ ] **Step 1: Rewrite `assert_puzzle` and add tests**

```rust
fn assert_puzzle(d: Difficulty, kind: RegionKind) // unique (count_solutions==1); let t=grade(&p); t.solved; t.hardest()<=Some(d); t.needs(d); if d==Easy { every step has easy_moves >= min(3, empty_cells) }
#[test] fn easy_puzzle() / medium_puzzle() / hard_puzzle() / expert_puzzle()   // 9×9 regular, via make_puzzle
#[test] fn easy_jigsaw_puzzle() / medium_jigsaw_puzzle()                       // 9×9 IrregularMap
#[test] fn easy_puzzles_keep_more_clues() // median clues over 10 Easy 9×9 puzzles >= 30
```

- [ ] **Step 2: Run to verify they fail**

Run: `cargo test -p sudoku-gen difficulty::`
Expected: FAIL (old digging misses the floor and flow).

- [ ] **Step 3: Implement `try_make_puzzle` and `make_puzzle`.**

- [ ] **Step 4: Run to verify they pass**

Run: `cargo test -p sudoku-gen --release difficulty::`
Expected: PASS.

- [ ] **Step 5: Commit**

`git commit -m "feat(generator): dig puzzles toward each level's ceiling, floor and flow"`

---

### Task 5: Measure and fill the supported-levels table

**Files:**
- Modify: `crates/generator/src/solve/difficulty.rs`
- Create: `crates/generator/examples/difficulty_report.rs` (kept as a tool; run with `--release`)

**Interfaces:**
- Produces: `impl Difficulty { pub fn supported(self, size: &BoardSize, irregular: bool) -> bool }`, a fixed `match` on (size, irregular, self). `try_make_puzzle` returns `None` immediately for unsupported combinations. `make_puzzle` panics with `"{level} is not supported for {n}x{n}{ jigsaw}"`.

- [ ] **Step 1: Write the report example.** For each size × {regular, jigsaw (≤9 only)} × level, run 40 fresh solutions through `try_make_puzzle` and print:
  - the success rate;
  - median and p95 time per success (including retries with fresh solutions);
  - median clues;
  - the minimum Easy moves seen.

  The example needs public grading APIs only.

- [ ] **Step 2: Run it**

Run: `cargo run -p sudoku-gen --release --example difficulty_report`
Expected: a table. Mark a combination supported when the success rate is ≥ 95% (counting up to 3 fresh solutions per success as the app does) and the p95 time is < 1 s natively. **If any level fails these bars at 9×9 regular, stop and report back with the numbers instead of marking it unsupported.** 9×9 is the main board and Bevy's only board, so that needs a design decision.

- [ ] **Step 3: Write the failing table test**

```rust
#[test] fn supported_table_matches_measurement() // asserts the exact table from Step 2, e.g. X9 regular: all four true; X4: Easy (and whatever else measured) true, Expert false
#[test] fn unsupported_is_refused() // try_make_puzzle returns None for an unsupported combo from the table
```

- [ ] **Step 4: Implement `supported` with the measured table; run**

Run: `cargo test -p sudoku-gen difficulty::`
Expected: PASS.

- [ ] **Step 5: Commit, recording the measurement output in the commit body**

`git commit -m "feat(generator): add the supported difficulty levels per board size"`

---

### Task 6: Generation time guard

**Files:**
- Modify: `crates/generator/src/solve/difficulty.rs`

- [ ] **Step 1: Write the test**

```rust
#[test] fn generation_stays_fast() // for each supported 9×9 level and 16×16 Easy: generate 3 puzzles (fresh solutions on None); total < 20 s in a debug build
```

- [ ] **Step 2: Run it**

Run: `cargo test -p sudoku-gen generation_stays_fast`
Expected: PASS. If it fails, optimize, keeping all Task 4 rules. For example:
- reuse one notes-only board per removal instead of re-parsing a string;
- stop `grade_within` at the first violation (it already returns early).

- [ ] **Step 3: Commit**

`git commit -m "test(generator): guard puzzle generation time"`

---

### Task 7: CLI

**Files:**
- Modify: `crates/generator/src/main.rs`

**Interfaces:**
- Consumes: `Difficulty::supported`, `grade` (Tasks 1, 5).
- Produces: `fn unsupported_levels_message(size: &BoardSize, irregular: bool, requested: Difficulty) -> String` (in `main.rs`). It returns "`{requested}` isn't available for {n}x{n}{ jigsaw}; choose one of: Easy, Medium…" listing the supported levels.

- [ ] **Step 1: Write the test** (in `main.rs` `#[cfg(test)]`)

```rust
#[test] fn unsupported_levels_message_lists_supported() // X4 regular, Expert -> contains "Expert", "4x4" and every level supported() says is available
```

- [ ] **Step 2: Run it**

Run: `cargo test -p sudoku-gen --features bin unsupported_levels`
Expected: FAIL.

- [ ] **Step 3: Implement.** Before generating, return `Err(anyhow!(unsupported_levels_message(..)))` when unsupported. After making a puzzle (non-export mode), print its grade: hardest tier and step count.

- [ ] **Step 4: Run tests and a manual check**

Run: `cargo test -p sudoku-gen --features bin` then `cargo run -p sudoku-gen --features bin -- --size 4 --difficulty expert`
Expected: PASS; the CLI prints the error and exits non-zero.

- [ ] **Step 5: Commit**

`git commit -m "feat(generator): refuse unsupported levels in the CLI and print the grade"`

---

### Task 8: Dioxus New game

**Files:**
- Modify: `crates/dioxus-game/src/generate.rs`, `crates/dioxus-game/src/ui/menus.rs`, `crates/dioxus-game/assets/main.css` (only if the hint needs a style)

**Interfaces:**
- Consumes: `Difficulty::supported`, `Difficulty::try_make_puzzle` (Tasks 4, 5).
- Produces (in `generate.rs`):
  - `pub fn clamp_difficulty(opts: NewGameOptions) -> NewGameOptions`: when unsupported, returns the hardest supported level for that size/jigsaw setting.
  - `try_generate_game` uses `try_make_puzzle` and returns `None` on a miss. The existing retry loop then tries a fresh solution.

- [ ] **Step 1: Write failing tests**

```rust
#[test] fn clamp_difficulty_moves_to_hardest_supported() // size 4, Expert -> hardest level supported() allows for 4x4
#[test] fn clamp_difficulty_keeps_supported_choice()     // size 9, Hard -> Hard
#[test] fn generates_every_supported_combination()       // replaces generates_every_size: each size × supported level yields a game
```

- [ ] **Step 2: Run to verify they fail**

Run: `cargo test -p sudoku-dioxus generate::`
Expected: FAIL.

- [ ] **Step 3: Implement.** In `NewGameMenu`:
  - difficulty buttons are `disabled` when `!d.supported(&BoardSize::from(size), irregular)`;
  - a hint `"Smaller boards offer fewer levels."` shows when any level is disabled;
  - every size or jigsaw change passes the options through `clamp_difficulty`;
  - Start is disabled when the combination is unsupported, as it is when the size doesn't fit.

- [ ] **Step 4: Run tests, clippy, and a browser check**

Run: `cargo test -p sudoku-dioxus` and `cargo clippy -p sudoku-dioxus --all-targets -- -D warnings`
Expected: PASS and clean. Then bundle the web build and check in Playwright:
- choose Expert, then 4×4: the selection moves and Expert is disabled;
- 9×9 Easy: the game starts.

- [ ] **Step 5: Commit**

`git commit -m "feat(dioxus-game): disable difficulty levels a board size doesn't support"`

---

### Task 9: Before/after numbers and PR

- [ ] **Step 1:** Run `cargo run -p sudoku-gen --release --example difficulty_report`, plus the "before" numbers from the spec's table, and put both in the PR description.
- [ ] **Step 2:** Run the full checks: `cargo fmt --all --check`, `cargo clippy --workspace --exclude sudoku-bevy --all-targets -- -D warnings`, `cargo test --workspace --exclude sudoku-bevy`, cspell.
- [ ] **Step 3:** Push and open the PR into `main` (conventional title, for example `feat(generator): grade difficulty by the techniques a player needs`).
