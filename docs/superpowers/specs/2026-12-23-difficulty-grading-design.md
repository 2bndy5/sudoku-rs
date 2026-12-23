# Difficulty grading that matches the label

Date: 2026-12-23
Crate: `crates/generator` (`sudoku-gen`), with small follow-ups in the frontends.

## Intent

Each difficulty level should be what it says. A non-expert should finish an Easy
9×9 in about five minutes, without notes and without guessing. Each harder level
should actually need the techniques its name promises.

Most Sudoku games clear a set number of random cells and call the result Easy,
Medium and so on. That often gives "easy" boards that aren't easy. This project
grades puzzles by the path a person would take to solve them, not by how many
holes they have.

### What's wrong today (measured)

`Difficulty::make_puzzle` clears cells at random while the puzzle stays solvable
with that level's allowed techniques, and stops when nothing more can be
cleared (with a 21% clue floor). Each level is only a ceiling. In 30 9×9
puzzles per level:

| Level | Clues (min/median/max) | Lowest level that can solve it |
|---|---|---|
| Easy | 22 / 24 / 26 | Easy 30 |
| Medium | 22 / 25 / 29 | Easy 17, Medium 13 |
| Hard | 22 / 24 / 27 | Easy 14, Medium 15, Hard 1 |
| Expert | 22 / 25 / 27 | Easy 12, Medium 17, Expert 1 |

- Easy is singles-only but sparse. Solving one single at a time, every Easy
  puzzle had at least one step where exactly one move existed on the whole
  board, and about 4 steps on average with only 1 or 2 moves.
- Easy counts naked singles ("this cell can only be a 7") as easy. Seeing one
  means ruling out every other number for that cell, which in practice needs
  notes. While testing it, the partner needed notes and the occasional guess on Easy, and took
  12–20 minutes per puzzle.
- The levels barely differ. There is no floor, so most "Hard" and "Expert"
  puzzles need nothing beyond Easy or Medium.
- Two mismatches in code:
  - box hidden singles ("the only place for 7 in this box") live inside
    `RegionLineReduction`, which is Medium. Easy's `HiddenSingles` only scans
    rows and columns.
  - Strategies apply everything they find in one sweep, so there's no per-step
    record to measure.

## Goals

1. Each level has a ceiling (no technique above its tier is needed) and a floor
   (at least one technique from its own tier is needed; Easy has no floor).
2. Easy flows: at every step, at least a few moves are available, so the player
   never hunts for the one move that exists.
3. The ladder (agreed):
   - **Easy:** hidden singles only (box, row, column). No notes needed.
   - **Medium:** notes become useful: naked singles, naked pairs, pointing
     (locked candidates type 1).
   - **Hard:** notes become required: box/line reduction (claiming), hidden
     pairs/triples, X-Wing.
   - **Expert:** chains such as Y-Wing.
4. Generation stays fast enough for the web build on a phone.

## Non-goals

- A weighted difficulty score (discussed, deferred). The trace makes it easy
  to add later.
- Changing how solutions are generated (`Board::generate`).
- Hints or technique explanations in the UI.
- New techniques beyond what the ladder needs (naked pairs and claiming are the
  only additions).

## Anti-goals (failure even if it "works")

- A label that lies: an Easy that needs notes, or a Hard that needs no Hard
  technique.
- Using clue counts to decide the level.
- Generation slow enough to visibly stall the "Generating…" screen for 9×9.

## Approaches considered

- **A. Generate, then grade and filter.** Keep today's digging, grade the
  finished puzzle, and regenerate when it misses. Simplest, but puzzles that
  need Hard or Expert are rare (1 in 30 measured), so most attempts are
  thrown away. Too slow on phones.
- **B. Dig toward the target (chosen).** While clearing cells, accept a
  removal only if the puzzle still meets the level's rules. Keep digging until
  the floor is met or nothing more can be removed. This steers toward the
  target instead of hoping for it.
- **C. Weighted score.** Give each technique a cost and define levels as score
  ranges. Grading by score needs the same traced solve, so it isn't faster by
  itself. Without hard rules, many easy steps can add up to a "Hard" score.
  It also needs tuning data we don't have. Deferred; the trace from B is
  what it would read.

The partner picked B, with rules only (no score).

## Design

### 1. Technique catalog with tiers

A single list of techniques, each with a tier (`Difficulty`) and an order
within its tier (easiest first):

| Tier | Technique | Today's code |
|---|---|---|
| Easy | Hidden single in a box | inside `RegionLineReduction` (split out) |
| Easy | Hidden single in a row or column | `HiddenSingles` |
| Medium | Naked single | `NakedSingles` (moves from Easy to Medium) |
| Medium | Naked pair | new |
| Medium | Pointing (locked candidates type 1) | `RegionLineReduction` |
| Hard | Claiming (box/line reduction) | new |
| Hard | Hidden pairs/triples | `HiddenSets` |
| Hard | X-Wing | `XWing` |
| Expert | Y-Wing | `YWing` |

Each technique exposes a non-mutating "find" that returns every application
available on the current board (a placement or a set of eliminations). The
existing `Strategy::apply` sweeps can stay for the solver's own use, or be
re-expressed on top of "find".

### 2. Traced, human-order solver

`grade(puzzle) -> Trace`. Starting from the puzzle with candidates computed:

- At each step, find the easiest technique that has at least one application,
  apply **one** application of it, and record a step: the technique, and how
  many Easy placements were available at that moment (the "move count").
- Stop when the board is solved (success) or no technique applies (stuck).

The trace answers:

- the hardest tier used (the ceiling check),
- whether the level's own tier was needed: a step used a technique of that tier
  because nothing easier applied (the floor check),
- the fewest moves available at any step (the Easy flow check).

### 3. Digging toward the target

`make_puzzle` keeps its shape: shuffle the cells and try clearing them one at a
time. A removal is kept only if the traced solve of the result:

- solves the puzzle uniquely using techniques at or below the level's tier, and
- for Easy, keeps every step's move count at or above the flow threshold
  (capped at the number of empty cells left, so the last few steps don't fail).

Digging stops when a full pass removes nothing. Then:

- if the floor is met, return the puzzle;
- otherwise try again from the same solution with a new shuffle, a few times;
  if it still misses, report failure so the caller generates a new solution.
  This mirrors `Board::generate` and the app's existing retry loop.

The 21% clue floor stays as a safety net. The debug print in `make_puzzle` goes.

### 4. API

- `Difficulty::make_puzzle(&solution) -> Board` stays for existing callers
  (CLI, Bevy, Dioxus), trying until it succeeds.
- New `Difficulty::try_make_puzzle(&solution) -> Option<Board>` for callers that
  want to yield between attempts (the Dioxus web build).
- New public `grade(&Board) -> Trace` (or `Board::grade`), so the CLI can show a
  puzzle's real grade and the frontends can use it later.

### 5. Levels each board size supports (decided)

Small boards rarely or never have room for the higher tiers' patterns (for
example X-Wing or Y-Wing on 4×4). A level is offered only where the generator
can meet its floor reliably. Unsupported levels are disabled in New game, the
same way large boards are disabled on small screens.

- The generator exposes which levels a size and region kind supports, for
  example `Difficulty::supported(&BoardSize, &RegionKind) -> bool` (or a list).
  The answer is a fixed table in code, filled in from measurement.
- "Reliably" means the floor is met within the retry budget in, say, 95% of
  attempts, fast enough for the web build. The builder measures each size ×
  regular/jigsaw × level and records the table (and the numbers behind it) in
  the code and the PR.
- `try_make_puzzle` returns `None` for an unsupported combination instead of
  looping. `make_puzzle` panics with a clear message, since callers must check
  first.
- Dioxus New game: difficulty buttons that the chosen size (and jigsaw setting)
  doesn't support are disabled, with a short hint. If the current choice becomes
  unsupported when the size changes, the selection moves to the hardest
  supported level. Start is disabled for an unsupported combination, as it is
  for a size that doesn't fit the screen.
- The Bevy frontend and the CLI check the same table: the CLI errors with the
  supported levels listed. The Bevy menu change can be a follow-up if its menu
  needs more work.

### 6. Tests

- Each new or re-tiered technique has a focused test board.
- For each level at 9×9, regular and jigsaw: generated puzzles have a unique
  solution, pass the ceiling and floor checks, and (Easy) pass the flow check.
- Generation-time checks for 9×9 at each level, with a generous bound, so a
  regression that makes generation far slower fails CI.
- Measure before and after (clues, tiers used, move counts) and record the
  numbers in the PR.
- The supported-levels table agrees with measurement: each supported
  combination meets its floor in a sampled run; unsupported ones are refused.
- Dioxus: New game disables unsupported levels and moves the selection when the
  size changes.

## Calls made while writing this up (check these)

- Medium, Hard and Expert have no flow threshold; only Easy does.
- Naked singles move from Easy to Medium, matching the ladder.
- Logic-only solving doubles as the uniqueness check: a puzzle solved without
  guessing has one solution.
- Saved games keep their stored difficulty label; no migration.

## Left to the builder

- The exact Easy flow threshold (start around 3 moves for 9×9 and scale with
  board size) and how many reshuffles to try before giving up.
- Whether "find" replaces the sweeping `apply` methods or sits beside them.
- Data shapes for applications and trace steps.
- Performance tactics (for example, not re-solving from scratch after every
  removal) as long as the rules above hold.
