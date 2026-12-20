use crate::item::Item;
use crate::player::Player;
use crate::shotgun::{Shell, Shotgun};

enum Turn {
    Player,
    Dealer,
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
        println!{"Reladed! Live:Blank | {}:{}", live, blank};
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

fn resolve_shoot(shell: Shell, shot_self: bool) -> (bool, TurnResult) {
    match (shell, shot_self){
        (Shell::Live, _) => (true, TurnResult::SwitchTurn),
        (Shell::Blank, true) => (false, TurnResult::KeepTurn),
        (Shell::Blank, false) => (false, TurnResult::SwitchTurn),
    }
}

fn deal_items(player: &mut Player, count: usize){
    for _ in 0..count {
        player.add_item(Item::random());
    }
}

fn process_action(player: &mut Player, dealer: &mut Player, shotgun: &mut Shotgun) -> TurnResult {
    let mut choice = String::new();

    std::io::stdin()
        .read_line(&mut choice)
        .unwrap();

    match choice.trim() {
        "1" | "2" => {
            let shot_self = choice.trim() == "2";
            let shell = shotgun.fire().expect("gun seems to be empty");
            let (damage, result) = resolve_shoot(shell, shot_self);
            let shooter = player.get_name().to_string();
            let target = if shot_self { player } else { dealer };
            announce(&shooter, target.get_name(), shell);
            if damage {
                target.lose_life();
            }
            result
        },
        "3" => TurnResult::Quit,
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
                process_action(&mut player, &mut dealer, &mut shotgun)
            }

            Turn::Dealer => {
                println!("\nDealer's turn!");
                let shell = shotgun.fire().expect("gun seems to be empty");
                // Always shoots the player
                let (damage, result) = resolve_shoot(shell, false);
                announce(dealer.get_name(), player.get_name(), shell);
                if damage {
                    player.lose_life();
                }
                result
            }
        };

        match result {
            TurnResult::KeepTurn => {
                // Current player gets another turn.
            }

            TurnResult::SwitchTurn => {
                current_turn = match current_turn {
                    Turn::Player => Turn::Dealer,
                    Turn::Dealer => Turn::Player,
                };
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
    let max_items = rand::random_range(1..=3);
    deal_items(&mut player, max_items);
    deal_items(&mut dealer, max_items);

    let outcome = play_round(&mut player, &mut dealer, &mut shotgun, Turn::Player);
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
    fn live_shell_always_damage_and_switches() {
        assert_eq!(resolve_shoot(Shell::Live, true), (true, TurnResult::SwitchTurn));
        assert_eq!(resolve_shoot(Shell::Live, false), (true, TurnResult::SwitchTurn));
    }

    #[test]
    fn blank_on_self_keeps_turn() {
        assert_eq!(resolve_shoot(Shell::Blank, true), (false, TurnResult::KeepTurn));
    }

    #[test]
    fn blank_on_opponent_switches_turn() {
        assert_eq!(resolve_shoot(Shell::Blank, false), (false, TurnResult::SwitchTurn));
    }
}