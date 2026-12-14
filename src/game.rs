use crate::player::Player;

enum Turn {
    Player,
    Dealer,
}

enum TurnResult {
    KeepTurn,
    SwitchTurn,
    Quit,
}

fn present_items() {
    println!("Enter 1: Lose a life");
    println!("Enter 2: Heal");
    println!("Enter 3: Quit");
}

fn process_action(player: &mut Player) -> TurnResult {
    let mut choice = String::new();

    std::io::stdin()
        .read_line(&mut choice)
        .unwrap();

    match choice.trim() {
        "1" => {
            player.lose_life();
            TurnResult::SwitchTurn
        }

        "2" => {
            player.heal();
            TurnResult::SwitchTurn
        }

        "3" => TurnResult::Quit,

        _ => {
            println!("Invalid choice!");
            TurnResult::KeepTurn
        }
    }
}

pub fn start() {
    println!("Starting the game...");

    let mut player = Player::new("Player".to_string());
    let mut dealer = Player::new("Dealer".to_string());

    let mut current_turn = Turn::Player;

    loop {
        println!(
            "\nLives remaining: You: {} | Dealer: {}",
            player.get_lives(),
            dealer.get_lives()
        );

        // Check game-over condition
        if player.get_lives() == 0 {
            println!("YOU LOSE!");
            break;
        }

        if dealer.get_lives() == 0 {
            println!("YOU WIN!");
            break;
        }

        let result = match current_turn {
            Turn::Player => {
                println!("\nYour turn!");
                present_items();

                process_action(&mut player)
            }

            Turn::Dealer => {
                println!("\nDealer's turn!");

                // Temporary dealer behaviour:
                // Dealer loses one life to simulate an action.
                dealer.lose_life();

                TurnResult::SwitchTurn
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
                println!("You quit the game.");
                break;
            }
        }
    }

    println!("Game Over!");
}
