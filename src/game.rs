use crate::dealer_ai::{DealerAction, DealerView, decide};
use crate::item::Item;
use crate::player::Player;
use crate::shotgun::{Shell, Shotgun};
use rand::{Rng, RngExt};
use std::io::{self, BufRead, Write};

/// Safety valve so a misbehaving AI can never loop forever.
const MAX_DEALER_ACTIONS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Turn {
    Player,
    Dealer,
}

impl Turn {
    fn opponent(self) -> Turn {
        match self {
            Turn::Player => Turn::Dealer,
            Turn::Dealer => Turn::Player,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Turn::Player => "Player",
            Turn::Dealer => "Dealer",
        }
    }
}

#[derive(Debug, Default)]
struct RoundState {
    saw_active: bool,
    dealer_cuffed: bool,
    player_cuffed: bool,
    /// The shell the dealer peeked at with the Magnifying Glass.
    dealer_known_shell: Option<Shell>,
}

impl RoundState {
    fn is_cuffed(&self, who: Turn) -> bool {
        match who {
            Turn::Player => self.player_cuffed,
            Turn::Dealer => self.dealer_cuffed,
        }
    }

    fn set_cuffed(&mut self, who: Turn, value: bool) {
        match who {
            Turn::Player => self.player_cuffed = value,
            Turn::Dealer => self.dealer_cuffed = value,
        }
    }
}

/// Who plays next after `current` finishes with a turn-ending action.
/// A handcuffed opponent is skipped once (and freed).
fn next_turn(current: Turn, state: &mut RoundState) -> Turn {
    let opponent = current.opponent();
    if state.is_cuffed(opponent) {
        state.set_cuffed(opponent, false);
        current
    } else {
        opponent
    }
}

#[derive(Debug, PartialEq)]
enum TurnResult {
    KeepTurn,
    SwitchTurn,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RoundOutcome {
    PlayerWon,
    DealerWon,
    /// The gun ran out of shells with both players still alive.
    Draw,
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    ShootDealer,
    ShootSelf,
    Quit,
    UseItem,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ItemChoice {
    Use(usize),
    Cancel,
}

#[derive(Debug, Default)]
struct RoundStats {
    turns: u32,
    shots_fired: u32,
    damage_to_dealer: u8,
    damage_to_player: u8,
    player_items_used: u32,
    dealer_items_used: u32,
}

// ---------------------------------------------------------------------------
// Pure rule helpers
// ---------------------------------------------------------------------------

fn resolve_shoot(shell: Shell, shot_self: bool, saw_active: bool) -> (u8, TurnResult) {
    match (shell, shot_self) {
        (Shell::Live, _) => (if saw_active { 2 } else { 1 }, TurnResult::SwitchTurn),
        (Shell::Blank, true) => (0, TurnResult::KeepTurn),
        (Shell::Blank, false) => (0, TurnResult::SwitchTurn),
    }
}

fn parse_action(input: &str) -> Option<Action> {
    match input.trim() {
        "1" => Some(Action::ShootDealer),
        "2" => Some(Action::ShootSelf),
        "3" => Some(Action::Quit),
        "4" => Some(Action::UseItem),
        _ => None,
    }
}

/// `0` cancels, `1..=len` picks an item.
fn parse_item_choice(input: &str, len: usize) -> Option<ItemChoice> {
    let n: usize = input.trim().parse().ok()?;
    match n {
        0 => Some(ItemChoice::Cancel),
        n if n <= len => Some(ItemChoice::Use(n - 1)),
        _ => None,
    }
}

fn format_items(items: &[Item]) -> String {
    if items.is_empty() {
        "none".to_string()
    } else {
        items
            .iter()
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn plural(n: u8) -> &'static str {
    if n == 1 { "life" } else { "lives" }
}

// ---------------------------------------------------------------------------
// Input helpers (all reads go through a `BufRead`, so they can be scripted)
// ---------------------------------------------------------------------------

fn prompt() {
    print!("> ");
    let _ = io::stdout().flush();
}

/// Reads one trimmed line. `None` means end of input (or a read error).
fn read_line(input: &mut impl BufRead) -> Option<String> {
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_string()),
    }
}

/// Keeps asking until the player enters a valid menu option.
/// End of input is treated as quitting.
fn read_action(input: &mut impl BufRead) -> Action {
    loop {
        prompt();
        let Some(line) = read_line(input) else {
            println!("\nInput closed.");
            return Action::Quit;
        };
        match parse_action(&line) {
            Some(action) => return action,
            None => println!("Invalid choice! Enter 1, 2, 3 or 4."),
        }
    }
}

/// Shows the inventory and keeps asking until a valid pick (or cancel).
/// `None` means end of input.
fn read_item_choice(input: &mut impl BufRead, items: &[Item]) -> Option<ItemChoice> {
    for (i, item) in items.iter().enumerate() {
        println!("{}: {}", i + 1, item);
    }
    println!("0: Cancel");
    loop {
        prompt();
        let line = read_line(input)?;
        match parse_item_choice(&line, items.len()) {
            Some(choice) => return Some(choice),
            None => println!("Invalid item! Enter a number from 0 to {}.", items.len()),
        }
    }
}

fn ask_play_again(input: &mut impl BufRead) -> bool {
    loop {
        println!("\nPlay again? (y/n)");
        prompt();
        match read_line(input).as_deref() {
            Some("y" | "Y" | "yes" | "Yes" | "YES") => return true,
            Some("n" | "N" | "no" | "No" | "NO") | None => return false,
            Some(_) => println!("Please answer y or n."),
        }
    }
}

// ---------------------------------------------------------------------------
// Round
// ---------------------------------------------------------------------------

struct Round {
    player: Player,
    dealer: Player,
    shotgun: Shotgun,
    state: RoundState,
    stats: RoundStats,
}

impl Round {
    /// Random HP: same for both players
    fn new(rng: &mut impl Rng) -> Self {
        let max_hp: u8 = rng.random_range(2..=4);
        let mut player = Player::new(max_hp);
        let mut dealer = Player::new(max_hp);
        let item_count: usize = rng.random_range(1..=3);
        for _ in 0..item_count {
            player.add_item(Item::random(rng));
            dealer.add_item(Item::random(rng));
        }

        let mut shotgun = Shotgun::new();
        shotgun.load_for_hp(max_hp, rng);
        Self {
            player,
            dealer,
            shotgun,
            state: RoundState::default(),
            stats: RoundStats::default(),
        }
    }

    fn fighter(&self, who: Turn) -> &Player {
        match who {
            Turn::Player => &self.player,
            Turn::Dealer => &self.dealer,
        }
    }

    fn fighter_mut(&mut self, who: Turn) -> &mut Player {
        match who {
            Turn::Player => &mut self.player,
            Turn::Dealer => &mut self.dealer,
        }
    }

    fn print_status(&self) {
        println!(
            "\nLives: You {}/{} | Dealer {}/{}    Shells left: {}",
            self.player.get_lives(),
            self.player.get_max_lives(),
            self.dealer.get_lives(),
            self.dealer.get_max_lives(),
            self.shotgun.remaining()
        );
        println!("Your items:   {}", format_items(self.player.items()));
        println!("Dealer items: {}", format_items(self.dealer.items()));
        let mut effects = Vec::new();
        if self.state.saw_active {
            effects.push("Hand Saw armed (next shot deals 2)");
        }
        if self.state.dealer_cuffed {
            effects.push("Dealer is handcuffed");
        }
        if self.state.player_cuffed {
            effects.push("You are handcuffed");
        }
        if !effects.is_empty() {
            println!("Active: {}", effects.join(" | "));
        }
    }

    /// Fires the current shell. `shooter` aims at themselves when `shot_self`.
    fn take_shot(&mut self, shooter: Turn, shot_self: bool) -> TurnResult {
        let Some(shell) = self.shotgun.fire() else {
            return TurnResult::KeepTurn;
        };
        self.state.dealer_known_shell = None;
        let (damage, result) = resolve_shoot(shell, shot_self, self.state.saw_active);
        self.state.saw_active = false;
        self.stats.shots_fired += 1;

        let target_turn = if shot_self {
            shooter
        } else {
            shooter.opponent()
        };
        let target_name = if shot_self {
            "themselves"
        } else {
            target_turn.name()
        };
        match shell {
            Shell::Live => println!(
                "{} shoots {target_name}: LIVE! {} loses {damage} {}.",
                shooter.name(),
                target_turn.name(),
                plural(damage)
            ),
            Shell::Blank => println!("{} shoots {target_name}: blank.", shooter.name()),
        }

        let target = self.fighter_mut(target_turn);
        let before = target.get_lives();
        target.lose_lives(damage);
        let dealt = before - target.get_lives();
        match target_turn {
            Turn::Player => self.stats.damage_to_player += dealt,
            Turn::Dealer => self.stats.damage_to_dealer += dealt,
        }
        result
    }

    /// Applies an item's effect for `user` (shared by the player and the dealer).
    /// Returns `Err(reason)` without changing anything if the item can't be used
    /// right now, so it is not consumed.
    fn apply_item(&mut self, item: Item, user: Turn) -> Result<(), &'static str> {
        let opponent = user.opponent();
        match item {
            Item::Cigarettes if self.fighter(user).is_full_health() => {
                return Err("Already at full health.");
            }
            Item::HandSaw if self.state.saw_active => {
                return Err("The saw is already sharpened.");
            }
            Item::Handcuffs if self.state.is_cuffed(opponent) => {
                return Err("Opponent is already handcuffed.");
            }
            _ => {}
        }

        println!("{} uses {item}.", user.name());
        match item {
            Item::Cigarettes => {
                let fighter = self.fighter_mut(user);
                fighter.heal();
                println!(
                    "{} now has {}/{} lives.",
                    user.name(),
                    fighter.get_lives(),
                    fighter.get_max_lives()
                );
            }
            Item::MagnifyingGlass => {
                let shell = self.shotgun.peek();
                match (user, shell) {
                    (Turn::Player, Some(shell)) => println!("The current shell is: {shell}"),
                    (Turn::Dealer, shell) => {
                        // The dealer remembers it; the player isn't told.
                        self.state.dealer_known_shell = shell;
                        println!("The dealer squints at the chamber...");
                    }
                    (Turn::Player, None) => {}
                }
            }
            Item::Beer => {
                if let Some(shell) = self.shotgun.fire() {
                    self.state.dealer_known_shell = None;
                    println!("Ejected shell: {shell}");
                }
            }
            Item::HandSaw => {
                self.state.saw_active = true;
                println!("The next shot deals double damage if it is live.");
            }
            Item::Handcuffs => {
                self.state.set_cuffed(opponent, true);
                println!("{} is handcuffed and will skip a turn.", opponent.name());
            }
        }
        match user {
            Turn::Player => self.stats.player_items_used += 1,
            Turn::Dealer => self.stats.dealer_items_used += 1,
        }
        Ok(())
    }

    fn player_use_item(&mut self, input: &mut impl BufRead) -> TurnResult {
        if self.player.items().is_empty() {
            println!("You have no items.");
            return TurnResult::KeepTurn;
        }
        let items = self.player.items().to_vec();
        match read_item_choice(input, &items) {
            None => {
                println!("\nInput closed.");
                TurnResult::Quit
            }
            Some(ItemChoice::Cancel) => TurnResult::KeepTurn,
            Some(ItemChoice::Use(index)) => {
                match self.apply_item(items[index], Turn::Player) {
                    // Only consume the item once it was actually used.
                    Ok(()) => {
                        self.player.take_item(index);
                    }
                    Err(reason) => println!("{reason}"),
                }
                TurnResult::KeepTurn
            }
        }
    }

    fn player_turn(&mut self, input: &mut impl BufRead) -> TurnResult {
        println!("\nYour turn!");
        println!("Enter 1: Shoot Dealer | 2: Shoot Yourself | 3: Quit | 4: Use Item");
        match read_action(input) {
            Action::ShootDealer => self.take_shot(Turn::Player, false),
            Action::ShootSelf => self.take_shot(Turn::Player, true),
            Action::Quit => TurnResult::Quit,
            Action::UseItem => self.player_use_item(input),
        }
    }

    fn dealer_view(&self) -> DealerView<'_> {
        let (live_left, blank_left) = self.shotgun.fetch_counts();
        DealerView {
            lives: self.dealer.get_lives(),
            max_lives: self.dealer.get_max_lives(),
            player_lives: self.player.get_lives(),
            items: self.dealer.items(),
            known_shell: self.state.dealer_known_shell,
            live_left,
            blank_left,
            saw_active: self.state.saw_active,
            player_cuffed: self.state.player_cuffed,
        }
    }

    fn dealer_turn(&mut self) -> TurnResult {
        println!("\nDealer's turn!");
        for _ in 0..MAX_DEALER_ACTIONS {
            let action = decide(&self.dealer_view());
            match action {
                DealerAction::ShootPlayer => return self.take_shot(Turn::Dealer, false),
                DealerAction::ShootSelf => return self.take_shot(Turn::Dealer, true),
                DealerAction::UseItem(item) => {
                    let Some(index) = self.dealer.find_item(item) else {
                        break;
                    };
                    if self.apply_item(item, Turn::Dealer).is_err() {
                        break;
                    }
                    self.dealer.take_item(index);
                }
            }
        }
        // Fallback: never stall, just shoot.
        self.take_shot(Turn::Dealer, false)
    }

    fn play(&mut self, input: &mut impl BufRead, first: Turn) -> RoundOutcome {
        let (live, blank) = self.shotgun.fetch_counts();
        println!("\nShotgun loaded! Live:Blank | {live}:{blank}");
        let mut current = first;
        loop {
            if self.player.get_lives() == 0 {
                return RoundOutcome::DealerWon;
            }
            if self.dealer.get_lives() == 0 {
                return RoundOutcome::PlayerWon;
            }
            if self.shotgun.is_empty() {
                println!("\nThe shotgun is empty!");
                return RoundOutcome::Draw;
            }
            self.print_status();

            let result = match current {
                Turn::Player => self.player_turn(input),
                Turn::Dealer => self.dealer_turn(),
            };

            match result {
                TurnResult::KeepTurn => {}
                TurnResult::SwitchTurn => {
                    self.stats.turns += 1;
                    let skipped = self.state.is_cuffed(current.opponent());
                    let next = next_turn(current, &mut self.state);
                    if skipped {
                        println!("{} is handcuffed and skips a turn!", next.opponent().name());
                    }
                    current = next;
                }
                TurnResult::Quit => return RoundOutcome::Quit,
            }
        }
    }

    fn print_summary(&self, outcome: RoundOutcome) {
        println!("\n===== Round summary =====");
        println!(
            "Result:          {}",
            match outcome {
                RoundOutcome::PlayerWon => "You won!",
                RoundOutcome::DealerWon => "The dealer won.",
                RoundOutcome::Draw => "Draw: the shotgun ran out of shells.",
                RoundOutcome::Quit => "You quit.",
            }
        );
        println!(
            "Final lives:     You {}/{} | Dealer {}/{}",
            self.player.get_lives(),
            self.player.get_max_lives(),
            self.dealer.get_lives(),
            self.dealer.get_max_lives()
        );
        println!("Turns played:    {}", self.stats.turns);
        println!("Shots fired:     {}", self.stats.shots_fired);
        println!(
            "Damage taken:    You {} | Dealer {}",
            self.stats.damage_to_player, self.stats.damage_to_dealer
        );
        println!(
            "Items used:      You {} | Dealer {}",
            self.stats.player_items_used, self.stats.dealer_items_used
        );
        println!("=========================");
    }
}

pub fn start() {
    let mut rng = rand::rng();
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let (mut wins, mut losses, mut draws) = (0u32, 0u32, 0u32);

    println!("=== Roulette ===");
    println!(
        "Outlast the dealer. Live shells hurt, blanks don't. Run out of shells and it's a draw."
    );

    loop {
        println!("\nStarting the game...");
        let mut round = Round::new(&mut rng);
        let outcome = round.play(&mut input, Turn::Player);
        match outcome {
            RoundOutcome::PlayerWon => {
                wins += 1;
                println!("\nYOU WIN!");
            }
            RoundOutcome::DealerWon => {
                losses += 1;
                println!("\nYOU LOSE!");
            }
            RoundOutcome::Draw => {
                draws += 1;
                println!("\nDRAW! The shotgun is empty and both of you are still standing.");
            }
            RoundOutcome::Quit => println!("\nYou quit the game."),
        }
        round.print_summary(outcome);

        if outcome == RoundOutcome::Quit || !ask_play_again(&mut input) {
            break;
        }
    }

    println!("\nSession record: {wins} win(s), {losses} loss(es), {draws} draw(s).");
    println!("Game Over!");
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;
    use std::io::Cursor;

    fn round_with(player_hp: u8, dealer_hp: u8) -> Round {
        Round {
            player: Player::new(player_hp),
            dealer: Player::new(dealer_hp),
            shotgun: Shotgun::new(),
            state: RoundState::default(),
            stats: RoundStats::default(),
        }
    }

    fn load(round: &mut Round, live: u8, blank: u8) {
        round
            .shotgun
            .load(live, blank, &mut StdRng::seed_from_u64(0));
    }

    // --- rules -----------------------------------------------------------

    #[test]
    fn live_shell_damages_one_and_switches() {
        assert_eq!(
            resolve_shoot(Shell::Live, true, false),
            (1, TurnResult::SwitchTurn)
        );
        assert_eq!(
            resolve_shoot(Shell::Live, false, false),
            (1, TurnResult::SwitchTurn)
        );
    }

    #[test]
    fn saw_doubles_live_damage() {
        assert_eq!(
            resolve_shoot(Shell::Live, false, true),
            (2, TurnResult::SwitchTurn)
        );
    }

    #[test]
    fn saw_does_not_change_blank() {
        assert_eq!(
            resolve_shoot(Shell::Blank, true, true),
            (0, TurnResult::KeepTurn)
        );
        assert_eq!(
            resolve_shoot(Shell::Blank, false, true),
            (0, TurnResult::SwitchTurn)
        );
    }

    #[test]
    fn blank_on_self_keeps_turn() {
        assert_eq!(
            resolve_shoot(Shell::Blank, true, false),
            (0, TurnResult::KeepTurn)
        );
    }

    #[test]
    fn blank_on_opponent_switches_turn() {
        assert_eq!(
            resolve_shoot(Shell::Blank, false, false),
            (0, TurnResult::SwitchTurn)
        );
    }

    #[test]
    fn cuffed_dealer_is_skipped_once() {
        let mut state = RoundState {
            dealer_cuffed: true,
            ..Default::default()
        };
        assert_eq!(next_turn(Turn::Player, &mut state), Turn::Player);
        assert!(!state.dealer_cuffed);
        assert_eq!(next_turn(Turn::Player, &mut state), Turn::Dealer);
    }

    #[test]
    fn cuffed_player_is_skipped_once() {
        let mut state = RoundState {
            player_cuffed: true,
            ..Default::default()
        };
        assert_eq!(next_turn(Turn::Dealer, &mut state), Turn::Dealer);
        assert!(!state.player_cuffed);
        assert_eq!(next_turn(Turn::Dealer, &mut state), Turn::Player);
    }

    #[test]
    fn dealer_cuff_does_not_affect_dealer_to_player_handoff() {
        let mut state = RoundState {
            dealer_cuffed: true,
            ..Default::default()
        };
        assert_eq!(next_turn(Turn::Dealer, &mut state), Turn::Player);
        assert!(state.dealer_cuffed);
    }

    // --- parsing ---------------------------------------------------------

    #[test]
    fn parses_menu_actions() {
        assert_eq!(parse_action("1"), Some(Action::ShootDealer));
        assert_eq!(parse_action(" 2 \n"), Some(Action::ShootSelf));
        assert_eq!(parse_action("3"), Some(Action::Quit));
        assert_eq!(parse_action("4"), Some(Action::UseItem));
        assert_eq!(parse_action("5"), None);
        assert_eq!(parse_action(""), None);
        assert_eq!(parse_action("abc"), None);
    }

    #[test]
    fn parses_item_choices() {
        assert_eq!(parse_item_choice("0", 3), Some(ItemChoice::Cancel));
        assert_eq!(parse_item_choice("1", 3), Some(ItemChoice::Use(0)));
        assert_eq!(parse_item_choice("3", 3), Some(ItemChoice::Use(2)));
        assert_eq!(parse_item_choice("4", 3), None);
        assert_eq!(parse_item_choice("-1", 3), None);
        assert_eq!(parse_item_choice("x", 3), None);
    }

    #[test]
    fn invalid_menu_input_is_retried() {
        let mut input = Cursor::new("garbage\n\n9\n2\n");
        assert_eq!(read_action(&mut input), Action::ShootSelf);
    }

    #[test]
    fn eof_means_quit_not_panic() {
        assert_eq!(read_action(&mut Cursor::new("")), Action::Quit);
        assert_eq!(read_line(&mut Cursor::new("")), None);
    }

    #[test]
    fn play_again_answers() {
        assert!(ask_play_again(&mut Cursor::new("y\n")));
        assert!(!ask_play_again(&mut Cursor::new("n\n")));
        assert!(ask_play_again(&mut Cursor::new("maybe\nyes\n")));
        assert!(!ask_play_again(&mut Cursor::new("")));
    }

    // --- items -----------------------------------------------------------

    #[test]
    fn cigarettes_heal_but_are_refused_at_full_health() {
        let mut round = round_with(3, 3);
        assert!(round.apply_item(Item::Cigarettes, Turn::Player).is_err());
        round.player.lose_lives(2);
        assert!(round.apply_item(Item::Cigarettes, Turn::Player).is_ok());
        assert_eq!(round.player.get_lives(), 2);
    }

    #[test]
    fn handcuffs_target_the_opponent_and_do_not_stack() {
        let mut round = round_with(3, 3);
        assert!(round.apply_item(Item::Handcuffs, Turn::Player).is_ok());
        assert!(round.state.dealer_cuffed);
        assert!(!round.state.player_cuffed);
        assert!(round.apply_item(Item::Handcuffs, Turn::Player).is_err());
        assert!(round.apply_item(Item::Handcuffs, Turn::Dealer).is_ok());
        assert!(round.state.player_cuffed);
    }

    #[test]
    fn hand_saw_arms_once() {
        let mut round = round_with(3, 3);
        assert!(round.apply_item(Item::HandSaw, Turn::Player).is_ok());
        assert!(round.state.saw_active);
        assert!(round.apply_item(Item::HandSaw, Turn::Dealer).is_err());
    }

    #[test]
    fn beer_ejects_the_current_shell_and_clears_dealer_memory() {
        let mut round = round_with(3, 3);
        load(&mut round, 1, 1);
        round.state.dealer_known_shell = round.shotgun.peek();
        assert!(round.apply_item(Item::Beer, Turn::Player).is_ok());
        assert_eq!(round.shotgun.remaining(), 1);
        assert_eq!(round.state.dealer_known_shell, None);
    }

    #[test]
    fn dealer_magnifying_glass_is_remembered_and_player_peek_is_not() {
        let mut round = round_with(3, 3);
        load(&mut round, 1, 0);
        assert!(
            round
                .apply_item(Item::MagnifyingGlass, Turn::Player)
                .is_ok()
        );
        assert_eq!(round.state.dealer_known_shell, None);
        assert!(
            round
                .apply_item(Item::MagnifyingGlass, Turn::Dealer)
                .is_ok()
        );
        assert_eq!(round.state.dealer_known_shell, Some(Shell::Live));
        // Magnifying glass never fires the gun.
        assert_eq!(round.shotgun.remaining(), 1);
    }

    #[test]
    fn items_are_only_consumed_when_used() {
        let mut round = round_with(3, 3);
        round.player.add_item(Item::Cigarettes);
        // Full health: refused, so the item stays in the inventory.
        let mut input = Cursor::new("1\n");
        assert_eq!(round.player_use_item(&mut input), TurnResult::KeepTurn);
        assert_eq!(round.player.items(), &[Item::Cigarettes]);
        // After taking damage it works and is consumed.
        round.player.lose_lives(1);
        let mut input = Cursor::new("1\n");
        round.player_use_item(&mut input);
        assert!(round.player.items().is_empty());
        assert_eq!(round.player.get_lives(), 3);
    }

    #[test]
    fn cancelling_the_item_menu_keeps_the_item_and_the_turn() {
        let mut round = round_with(3, 3);
        round.player.add_item(Item::Beer);
        let mut input = Cursor::new("0\n");
        assert_eq!(round.player_use_item(&mut input), TurnResult::KeepTurn);
        assert_eq!(round.player.items().len(), 1);
    }

    #[test]
    fn eof_in_the_item_menu_quits() {
        let mut round = round_with(3, 3);
        round.player.add_item(Item::Beer);
        assert_eq!(
            round.player_use_item(&mut Cursor::new("")),
            TurnResult::Quit
        );
    }

    // --- shooting --------------------------------------------------------

    #[test]
    fn live_shot_with_saw_deals_two_and_clears_state() {
        let mut round = round_with(4, 4);
        load(&mut round, 1, 0);
        round.state.saw_active = true;
        round.state.dealer_known_shell = Some(Shell::Live);
        let result = round.take_shot(Turn::Player, false);
        assert_eq!(result, TurnResult::SwitchTurn);
        assert_eq!(round.dealer.get_lives(), 2);
        assert!(!round.state.saw_active);
        assert_eq!(round.state.dealer_known_shell, None);
        assert_eq!(round.stats.damage_to_dealer, 2);
    }

    #[test]
    fn damage_stat_does_not_count_overkill() {
        let mut round = round_with(4, 1);
        load(&mut round, 1, 0);
        round.state.saw_active = true;
        round.take_shot(Turn::Player, false);
        assert_eq!(round.dealer.get_lives(), 0);
        assert_eq!(round.stats.damage_to_dealer, 1);
    }

    #[test]
    fn blank_on_self_keeps_turn_and_costs_nothing() {
        let mut round = round_with(3, 3);
        load(&mut round, 0, 1);
        assert_eq!(round.take_shot(Turn::Player, true), TurnResult::KeepTurn);
        assert_eq!(round.player.get_lives(), 3);
    }

    // --- dealer ----------------------------------------------------------

    #[test]
    fn dealer_uses_items_then_shoots_and_spends_them() {
        let mut round = round_with(3, 3);
        load(&mut round, 1, 0);
        round.dealer.add_item(Item::HandSaw);
        // Gun holds only a live shell, so the dealer deduces it: saw, then shoot.
        let result = round.dealer_turn();
        assert_eq!(result, TurnResult::SwitchTurn);
        assert!(round.dealer.items().is_empty());
        assert_eq!(round.player.get_lives(), 1);
    }

    #[test]
    fn dealer_heals_with_cigarettes_when_hurt() {
        let mut round = round_with(3, 3);
        load(&mut round, 2, 2);
        round.dealer.lose_lives(1);
        round.dealer.add_item(Item::Cigarettes);
        round.dealer_turn();
        assert_eq!(round.dealer.get_lives(), 3);
        assert!(round.dealer.items().is_empty());
    }

    // --- full rounds -----------------------------------------------------

    #[test]
    fn full_round_always_ends_with_a_winner_or_a_draw() {
        let (mut wins, mut losses, mut draws) = (0, 0, 0);
        for seed in 0..200 {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut round = Round::new(&mut rng);
            // Player always shoots the dealer; 500 scripted inputs is plenty.
            let mut input = Cursor::new("1\n".repeat(500));
            let outcome = round.play(&mut input, Turn::Player);
            match outcome {
                RoundOutcome::PlayerWon => {
                    wins += 1;
                    assert_eq!(round.dealer.get_lives(), 0);
                }
                RoundOutcome::DealerWon => {
                    losses += 1;
                    assert_eq!(round.player.get_lives(), 0);
                }
                RoundOutcome::Draw => {
                    draws += 1;
                    assert!(round.shotgun.is_empty());
                    assert!(round.player.get_lives() > 0);
                    assert!(round.dealer.get_lives() > 0);
                }
                RoundOutcome::Quit => panic!("seed {seed} unexpectedly quit"),
            }
            // The gun is never reloaded: at most MAX_SHELLS shells are ever fired.
            assert!(
                round.stats.shots_fired <= Shotgun::MAX_SHELLS as u32,
                "seed {seed}"
            );
        }
        // Sanity: the simulation exercises every ending.
        assert!(wins > 0 && losses > 0, "{wins}/{losses}/{draws}");
        // Draws only come from items (heals / ejected live shells) and stay uncommon.
        assert!(draws * 4 < 200, "too many draws: {draws}/200");
    }

    #[test]
    fn full_round_is_deterministic_for_a_seed() {
        let run = |seed| {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut round = Round::new(&mut rng);
            let mut input = Cursor::new("1\n".repeat(500));
            let outcome = round.play(&mut input, Turn::Player);
            (
                outcome,
                round.player.get_lives(),
                round.dealer.get_lives(),
                round.stats.shots_fired,
            )
        };
        assert_eq!(run(9), run(9));
    }

    #[test]
    fn quitting_mid_round_reports_quit() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut round = Round::new(&mut rng);
        let outcome = round.play(&mut Cursor::new("3\n"), Turn::Player);
        assert_eq!(outcome, RoundOutcome::Quit);
    }

    #[test]
    fn closed_stdin_mid_round_quits_instead_of_panicking() {
        let mut rng = StdRng::seed_from_u64(4);
        let mut round = Round::new(&mut rng);
        let outcome = round.play(&mut Cursor::new(""), Turn::Player);
        assert_eq!(outcome, RoundOutcome::Quit);
    }

    #[test]
    fn running_out_of_shells_with_both_alive_is_a_draw() {
        let mut round = round_with(3, 3);
        load(&mut round, 0, 2);
        // Player shoots self twice (blank, blank): gun empty, nobody hurt.
        let outcome = round.play(&mut Cursor::new("2\n2\n"), Turn::Player);
        assert_eq!(outcome, RoundOutcome::Draw);
        assert_eq!(round.player.get_lives(), 3);
        assert_eq!(round.dealer.get_lives(), 3);
    }

    #[test]
    fn the_gun_is_never_reloaded_mid_round() {
        let mut round = round_with(4, 4);
        load(&mut round, 1, 1);
        let outcome = round.play(&mut Cursor::new("1\n".repeat(50)), Turn::Player);
        assert_eq!(round.stats.shots_fired, 2);
        assert!(round.shotgun.is_empty());
        assert!(matches!(
            outcome,
            RoundOutcome::Draw | RoundOutcome::PlayerWon | RoundOutcome::DealerWon
        ));
    }

    #[test]
    fn beer_emptying_the_gun_ends_the_round_as_a_draw() {
        let mut round = round_with(3, 3);
        load(&mut round, 1, 0);
        round.player.add_item(Item::Beer);
        // 4 = use item, 1 = Beer: ejects the only shell.
        let outcome = round.play(&mut Cursor::new("4\n1\n"), Turn::Player);
        assert_eq!(outcome, RoundOutcome::Draw);
    }

    #[test]
    fn a_kill_on_the_last_shell_is_a_win_not_a_draw() {
        let mut round = round_with(3, 1);
        load(&mut round, 1, 0);
        let outcome = round.play(&mut Cursor::new("1\n"), Turn::Player);
        assert_eq!(outcome, RoundOutcome::PlayerWon);
    }

    #[test]
    fn without_items_the_gun_cannot_run_dry() {
        // The pigeonhole guarantee: with >= 2*hp-1 live shells and no healing or
        // ejecting, one player always dies before the gun is empty.
        for seed in 0..500 {
            let mut rng = StdRng::seed_from_u64(seed);
            let mut round = Round::new(&mut rng);
            while !round.player.items().is_empty() {
                round.player.take_item(0);
            }
            while !round.dealer.items().is_empty() {
                round.dealer.take_item(0);
            }
            let script: String = (0..500)
                .map(|_| if rng.random_bool(0.5) { "1\n" } else { "2\n" })
                .collect();
            let outcome = round.play(&mut Cursor::new(script), Turn::Player);
            assert!(
                matches!(outcome, RoundOutcome::PlayerWon | RoundOutcome::DealerWon),
                "seed {seed} ended with {outcome:?}"
            );
        }
    }

    #[test]
    fn new_round_respects_setup_rules() {
        for seed in 0..100 {
            let mut rng = StdRng::seed_from_u64(seed);
            let round = Round::new(&mut rng);
            let hp = round.player.get_max_lives();
            assert!((2..=4).contains(&hp));
            assert_eq!(round.dealer.get_max_lives(), hp);
            assert!((1..=3).contains(&round.player.items().len()));
            assert_eq!(round.player.items().len(), round.dealer.items().len());
            let (live, blank) = round.shotgun.fetch_counts();
            let total = live + blank;
            assert!(total > hp as usize && total <= Shotgun::MAX_SHELLS as usize);
            assert!(live >= 2 * hp as usize - 1 && (1..=2).contains(&blank));
        }
    }

    #[test]
    fn a_handcuffed_dealer_does_not_get_to_shoot() {
        let mut rng = StdRng::seed_from_u64(11);
        let mut round = Round::new(&mut rng);
        round.player.add_item(Item::Handcuffs);
        round.shotgun.load(0, 3, &mut rng);
        // 4 = use item, 1 = pick the first item (the cuffs were appended last, so
        // clear the others first to make "1" unambiguous), then shoot dealer.
        while round.player.items().len() > 1 {
            round.player.take_item(0);
        }
        round.dealer.take_item(0);
        let mut input = Cursor::new("4\n1\n1\n3\n");
        let outcome = round.play(&mut input, Turn::Player);
        assert_eq!(outcome, RoundOutcome::Quit);
        // Player shot the dealer once (a blank), the dealer was skipped, and the
        // player got the next turn, where they quit: no shot from the dealer.
        assert_eq!(round.stats.shots_fired, 1);
        assert_eq!(round.player.get_lives(), round.player.get_max_lives());
    }
}
