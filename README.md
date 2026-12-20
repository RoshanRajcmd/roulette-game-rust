# roulette-game-rust

A terminal-based **Roulette Game** written in Rust as a learning project.

You face a dealer across a shotgun loaded with a random mix of live and blank shells. Shoot the dealer or yourself, use items strategically, and be the last one standing.

## Rules

- Both players start with a random amount of HP (2–4).
- The live and blank shell counts are displayed when the gun is loaded at the start of the round.
- On each turn, you can choose one of the following actions:
  - **Shoot Dealer:** A live shell damages the dealer. The turn then passes to the dealer. A blank shell also passes the turn.
  - **Shoot Yourself:** A live shell damages you and passes the turn. A blank shell lets you keep your turn.
  - **Use Items:** Using an item does not end your turn.
  - **Quit:** Exit the game.
- The shotgun is loaded **once per round** and is never reloaded. It gets `2×HP−1` or `2×HP` live shells plus 1–2 blanks (4–6 shells at 2 HP, 8–10 at 4 HP). Damage can be split between the two players, so with that many live shells someone dies before the gun empties, unless items interfere (Cigarettes restore lives, Beer ejects shells). If the gun does run out while both players still have lives, the round is a **draw**.
- When a round ends you can choose to play again; a session win/loss/draw record is shown at the end.
- Each player starts with 1–3 random items. The maximum inventory capacity is 4.

### Items

| Item | Effect |
| --- | --- |
| Magnifying Glass | Reveals the current shell without firing. |
| Beer | Ejects the current shell and reveals it. |
| Cigarettes | Restores 1 HP, up to the maximum HP. |
| Hand Saw | Makes the next live shot deal 2 damage. |
| Handcuffs | Forces the dealer to skip its next turn. |

The round ends when either player reaches 0 HP, the shotgun runs empty (a draw), or the player quits. Beer can empty the gun early, so ejecting the last shell also ends the round in a draw.

**Note:** Each game consists of one round. Items that would have no effect (Cigarettes at full health, a second Hand Saw, cuffing an already-cuffed opponent) are refused and **not** consumed.

### The dealer

The dealer follows simple, fixed rules (see `src/dealer_ai.rs`), in priority order:

1. Smoke Cigarettes when hurt.
2. Cuff you if you aren't already cuffed.
3. If it knows the shell is live (Magnifying Glass, or deduced because only live shells remain): use the Hand Saw (if you have 2+ HP), then shoot you.
4. If it knows the shell is blank: shoot itself to keep the turn (with no reloads, this can burn the remaining shells into a draw).
5. Otherwise peek with the Magnifying Glass, then play the odds from the public live/blank counts. At 1 HP it never gambles on itself, and may use Beer to eject a shell first.

The dealer never sees your items' results, and only remembers a shell it actually peeked at.

## Requirements

- Rust toolchain (Edition 2024).
- Rust 1.85 or newer.
- Install Rust using [rustup](https://rustup.rs).

## Build, Run & Test

```bash
# Build (debug)
cargo build

# Build (optimized release)
cargo build --release

# Run the game
cargo run

# Run all unit tests
cargo test

# Format the code
cargo fmt

# Run Clippy
cargo clippy
```

### Running Specific Tests

```bash
# Run a specific test
cargo test heals_when_hurt

# Display test output
cargo test -- --nocapture
```

> **Design Notes:** Game rules are implemented using small, pure functions such as `resolve_shoot`, `next_turn`, and `decide`. This keeps the game logic easy to understand and unit test. I/O operations are separated into functions such as `process_action`, `choose_item`, and `start`.

## Project layout

| File                | Purpose                                                        |
| ------------------- | -------------------------------------------------------------- |
| `src/main.rs`       | Entry point.                                                   |
| `src/game.rs`       | Round state, turn flow, items, input handling, summary.        |
| `src/dealer_ai.rs`  | Pure `decide()` function for the dealer.                       |
| `src/shotgun.rs`    | Shell queue, loading and firing.                               |
| `src/player.rs`     | Lives and inventory.                                           |
| `src/item.rs`       | The five items.                                                |

## Testing notes

- All randomness goes through an injectable `Rng`, so tests use a seeded `StdRng` and are deterministic.
- All input goes through a `BufRead`, so tests drive whole rounds with scripted input (including invalid input and EOF).
- 68 unit tests, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` are clean.
