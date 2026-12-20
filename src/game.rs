use crate::item::Item;
use crate::player::Player;
use crate::shotgun::{Shell, Shotgun};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Turn {
    Player,
    Dealer,
}

#[derive(Debug, Default)]
struct RoundState {
    saw_active: bool,
    dealer_cuffed: bool,
}

fn next_turn(current: Turn, dealer_cuffed: &mut bool) -> Turn {
    match current {
        Turn::Player if *dealer_cuffed => {
            *dealer_cuffed = false;
            Turn::Player
        }
        Turn::Player => Turn::Dealer,
        Turn::Dealer => Turn::Player,
    }
}

#[derive(Debug, PartialEq)]
enum TurnResult {
    KeepTurn,
    SwitchTurn,
    Quit,
}

enum RoundOutcome {
    PlayerWon,
    DealerWon,
    Quit,
}

fn reload_if_empty(shotgun: &mut Shotgun) {
    if shotgun.is_empty() {
        shotgun.load_random();
        let (live, blank) = shotgun.fetch_counts();
        println! {"Reladed! Live:Blank | {}:{}", live, blank};
    }
}

fn announce(shooter: &str, target: &str, shell: Shell) {
    match shell {
        Shell::Live => println!("{shooter} shoots {target}: LIVE! {target} loses a life."),
        Shell::Blank => println!("{shooter} shoots {target}: blank."),
    }
}

fn choose_item(player: &mut Player) -> Option<Item> {
    if player.items().is_empty() {
        println!("No items.");
        return None;
    }
    for (i, item) in player.items().iter().enumerate() {
        println!("{}: {}", i + 1, item);
    }
    let mut input = String::new();
    std::io::stdin().read_line(&mut input).unwrap();
    let n: usize = input.trim().parse().ok()?;
    player.take_item(n.checked_sub(1)?)
}

fn resolve_shoot(shell: Shell, shot_self: bool, saw_active: bool) -> (u8, TurnResult) {
    match (shell, shot_self) {
        (Shell::Live, _) => (if saw_active { 2 } else { 1 }, TurnResult::SwitchTurn),
        (Shell::Blank, true) => (0, TurnResult::KeepTurn),
        (Shell::Blank, false) => (0, TurnResult::SwitchTurn),
    }
}

fn deal_items(player: &mut Player, count: usize) {
    for _ in 0..count {
        player.add_item(Item::random());
    }
}

fn process_action(
    player: &mut Player,
    dealer: &mut Player,
    shotgun: &mut Shotgun,
    state: &mut RoundState,
) -> TurnResult {
    let mut choice = String::new();

    std::io::stdin().read_line(&mut choice).unwrap();

    match choice.trim() {
        "1" | "2" => {
            let shot_self = choice.trim() == "2";
            let shell = shotgun.fire().expect("gun seems to be empty");
            let (damage, result) = resolve_shoot(shell, shot_self, state.saw_active);
            state.saw_active = false;
            let shooter = player.get_name().to_string();
            let target = if shot_self { player } else { dealer };
            announce(&shooter, target.get_name(), shell);
            target.lose_lives(damage);
            result
        }
        "3" => TurnResult::Quit,
        "4" => {
            match choose_item(player) {
                Some(item) => {
                    println!("You use {item}");
                    match item {
                        Item::Cigarettes => player.heal(),
                        Item::MagnifyingGlass => println!("Current shell: {:?}", shotgun.peek()),
                        Item::Beer => match shotgun.fire() {
                            Some(shell) => println!("Ejected: {:?}", shell),
                            None => {}
                        },
                        Item::HandSaw => state.saw_active = true,
                        Item::Handcuffs => state.dealer_cuffed = true,
                    }
                }
                None => println!("Invalid items."),
            }
            TurnResult::KeepTurn
        }
        _ => {
            println!("Invalid choice!");
            TurnResult::KeepTurn
        }
    }
}

fn play_round(
    player: &mut Player,
    dealer: &mut Player,
    shotgun: &mut Shotgun,
    mut current_turn: Turn,
    state: &mut RoundState,
) -> RoundOutcome {
    println!("Starting the game...");

    let max_hp = rand::random_range(2..=4);
    let mut player = Player::new("Player".to_string(), max_hp);
    let mut dealer = Player::new("Dealer".to_string(), max_hp);
    let mut current_turn = Turn::Player;
    let mut shotgun = Shotgun::new();

    loop {
        reload_if_empty(&mut shotgun);

        println!(
            "\nLives remaining: You: {} | Dealer: {}",
            player.get_lives(),
            dealer.get_lives()
        );

        // Check game-over condition
        if player.get_lives() == 0 {
            return RoundOutcome::DealerWon;
        }

        if dealer.get_lives() == 0 {
            return RoundOutcome::PlayerWon;
        }

        let result = match current_turn {
            Turn::Player => {
                println!("\nYour turn!");
                println!("Enter 1: Shoot Dealer | 2: Shoot Yourself | 3: Quit");
                process_action(&mut player, &mut dealer, &mut shotgun, state)
            }

            Turn::Dealer => {
                println!("\nDealer's turn!");
                let shell = shotgun.fire().expect("gun seems to be empty");
                // Always shoots the player
                let (damage, result) = resolve_shoot(shell, false, false);
                announce(dealer.get_name(), player.get_name(), shell);
                player.lose_lives(damage);
                result
            }
        };

        match result {
            TurnResult::KeepTurn => {
                // Current player gets another turn.
            }

            TurnResult::SwitchTurn => {
                let skipped = current_turn == Turn::Player && state.dealer_cuffed;
                current_turn = next_turn(current_turn, &mut state.dealer_cuffed);
                if skipped {
                    println!("Dealer is handcuffed and skips a turn!");
                }
            }

            TurnResult::Quit => {
                return RoundOutcome::Quit;
            }
        }
    }
}

pub fn start() {
    println!("Starting the game...");

    let max_hp = rand::random_range(2..=4);
    let mut player = Player::new("Player".to_string(), max_hp);
    let mut dealer = Player::new("Dealer".to_string(), max_hp);
    let mut shotgun = Shotgun::new();
    let mut state = RoundState::default();
    let max_items = rand::random_range(1..=3);
    deal_items(&mut player, max_items);
    deal_items(&mut dealer, max_items);

    let outcome = play_round(
        &mut player,
        &mut dealer,
        &mut shotgun,
        Turn::Player,
        &mut state,
    );
    match outcome {
        RoundOutcome::PlayerWon => println!("YOU WIN!"),
        RoundOutcome::DealerWon => println!("YOU LOSE!"),
        RoundOutcome::Quit => println!("You quit the game."),
    }
    println!("Game Over!");
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn cuffed_dealer_is_skipped_once() {
        let mut cuffed = true;
        assert_eq!(next_turn(Turn::Player, &mut cuffed), Turn::Player);
        assert!(!cuffed);
        assert_eq!(next_turn(Turn::Player, &mut cuffed), Turn::Dealer);
    }

    #[test]
    fn dealer_turn_always_goes_to_player() {
        let mut cuffed = true;
        assert_eq!(next_turn(Turn::Dealer, &mut cuffed), Turn::Player);
        assert!(cuffed);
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
}
