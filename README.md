# Guessing Game

A terminal user interface (TUI) reimagining of the classic guessing game from
[_The Rust Programming Language_](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html),
built with [`ratatui`](https://ratatui.rs/) and [`crossterm`](https://github.com/crossterm-rs/crossterm).

Guess the secret number between **0 and 100**. Get hints. Beat your best score.

---

## About this project

This was submitted for the **Turbin3 Builders Assignment1**, which asked
for a basic implementation of the Rust book's guessing game.

I already had solid Rust fundamentals coming in, and a 30-line `stdin` loop
didn't feel like very challenging exercise — so I rebuilt the assignment as a full
TUI application instead. Same game, but with proper state management, a
rendering loop, multi-screen navigation, and persistent best-score tracking.

## Demo

![Demo](./demo.gif)

## Features

- **Interactive TUI** rendered with `ratatui` — bordered layout, centered
  content, styled feedback, and a clean input row at the bottom.
- **Two screens** with their own input handling:
  - _Playing_ — guess input, live attempt counter, best-score display.
  - _Won_ — a brief win celebration, then a `Play Again / Quit` menu.
- **Live feedback** for every guess: `Too big!`, `Too small!`, `Invalid input`,
  out-of-range errors, and a blinking green win banner.
- **Persistent best score** — your fewest-attempts run is written to
  `highscore.txt` and loaded on startup, so the bar follows you across sessions.
- **Reset anytime** with `R` — new secret, fresh attempt count, same high score.
- Built on Rust **edition 2024**.

## Controls

### Playing screen

| Key         | Action          |
| ----------- | --------------- |
| `0-9`       | Type your guess |
| `Enter`     | Submit guess    |
| `Backspace` | Edit your input |
| `R`         | Reset the round |
| `Esc`       | Quit            |

### Won screen

| Key       | Action                         |
| --------- | ------------------------------ |
| `Up/Down` | Move between menu options      |
| `Enter`   | Select (`Play Again` / `Quit`) |

## Getting started

### Prerequisites

- Rust toolchain (edition 2024 — `rustc` 1.85 or newer recommended)

### Run it

```bash
git clone https://github.com/Deep-Thakkar-1910/Turbine_assignment1_TUI_version.git guessing-game-tui
cd guessing-game-tui
cargo run --release
```

The binary writes its high score to `highscore.txt` in the current working
directory. Delete that file to wipe the record.

## Project layout

```
guessing-game-tui/
├── Cargo.toml           # ratatui, crossterm, rand, color-eyre
├── highscore.txt        # persisted best score (gitignored)
└── src/
    └── main.rs          # everything: state, event loop, rendering
```

The whole app lives in a single `main.rs` — small enough to read in one sitting,
but structured around a clear `GameState` / `Screen` / `Message` model and split
into focused `render_*` and `handle_*_key_events` functions.

## How it works

- `GameState` holds the secret number, attempt count, current input buffer,
  active screen, last message, win timestamp, list selection, and best score.
- The main loop polls `crossterm` events with a 50 ms timeout so rendering stays
  responsive without busy-spinning.
- On a correct guess, the win message lingers for 2 seconds (tracked via
  `Instant`) before transitioning to the `Won` screen.
- `update_highscore` only writes to disk when the new attempt count beats the
  current best, keeping I/O minimal.

## Dependencies

| Crate        | Purpose                         |
| ------------ | ------------------------------- |
| `ratatui`    | Terminal UI widgets and layout  |
| `crossterm`  | Cross-platform terminal events  |
| `rand`       | Random secret-number generation |
| `color-eyre` | Pretty error reports            |

## Acknowledgements

- The original [Guessing Game tutorial](https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html) from _The Rust Programming Language_.
- The [Ratatui](https://ratatui.rs/) project and its examples.
- **Solana Turbin3** for the assignment that nudged me to build something more
  than the spec asked for.
