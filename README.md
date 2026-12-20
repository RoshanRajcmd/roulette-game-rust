# roulette-game-rust

A terminal-based **Roulette Game** written in Rust as a learning project.

You face a dealer across a shotgun loaded with a random mix of live and blank shells. Shoot the dealer or yourself, use items strategically, and be the last one standing.

## Rules

- Both players start with a random amount of HP (2–4).
- The shotgun holds 1–5 shells, with at least one live shell.
- Live and blank shell counts are displayed on every reload.
- On each turn, you can choose one of the following actions:
  - **Shoot Dealer:** A live shell damages the dealer. The turn then passes to the dealer. A blank shell also passes the turn.
  - **Shoot Yourself:** A live shell damages you and passes the turn. A blank shell lets you keep your turn.
  - **Use Items:** Using an item does not end your turn.
  - **Quit:** Exit the game.
- When the shotgun is empty, it automatically reloads before the next action.
- Each player starts with 1–3 random items. The maximum inventory capacity is 4.

### Items

| Item | Effect |
| --- | --- |
| Magnifying Glass | Reveals the current shell without firing. |
| Beer | Ejects the current shell and reveals it. |
| Cigarettes | Restores 1 HP, up to the maximum HP. |
| Hand Saw | Makes the next live shot deal 2 damage. |
| Handcuffs | Forces the dealer to skip its next turn. |

The game ends when either player reaches 0 HP or the player quits.

**Note:** Each game consists of one round.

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

## To Do

The remaining work is divided into learning chunks, with each chunk introducing or reinforcing a Rust concept through a game feature.

### 1. Dealer AI

- [ ] Implement a pure `decide()` function with unit tests.
- [ ] Create a shared `apply_item` function for both player and dealer.
- [ ] Integrate `decide()` into the dealer turn.
- [ ] Update `apply_item` to accept the user of the item (`Turn`).
- [ ] Make the dealer remember the shell revealed by the Magnifying Glass using `dealer_known_shell`.
- [ ] Clear the dealer's remembered shell after any shot or Beer usage.
- [ ] Update dealer decision rules:
  - Use the Magnifying Glass when the current shell is unknown.
  - Use the Hand Saw when the current shell is known to be live.
- [ ] Make dealer shots respect `saw_active` by passing `RoundState` to `dealer_shoot`.
- [ ] Optionally implement dealer usage of Beer and Handcuffs (requires a `player_cuffed` flag).

### 2. Input Handling & Error Management

- [ ] Replace `unwrap()` on stdin reads and `expect()` on `fire()` calls where input-driven errors are possible.
- [ ] Add a retry loop for invalid menu input.
- [ ] Handle stdin EOF gracefully without panicking.

### 3. Additional Testing

- [ ] Introduce injectable RNG for deterministic tests.
- [ ] Add a complete round simulation test.

### 4. Polish & Quality of Life

- [ ] Clear all compiler and Clippy warnings.
- [ ] Run `cargo fmt` and `cargo clippy` cleanly.
- [ ] Improve prompts and status displays:
  - Show player and dealer inventories.
  - Display a round summary.
- [ ] Add a play-again option.