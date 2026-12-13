use crate::player::Player;
use crate::shotgun::Shotgun;
use crate::shotgun::Shell;

pub fn start() {
    println!("Starting the game...");
    let mut player = Player::new("Player".to_string());
    let mut dealer = Player::new("Dealer".to_string());
    
    let sheels = vec![Shell{id: 1, is_blank: false}, Shell{id: 2, is_blank: true}];
    let mut shotgun = Shotgun::new(); 
    //push random number of shells upto 5 in size each can be flaged true/flase of the shell blank
    shotgun.shells.push(Shell{ id: 3, is_blank: true });
    
    loop {
        let mut player_lives = player.get_lives();
        let mut dealer_lives = dealer.get_lives();
        println!("Lives remaning: You: {} Dealer: {}", player_lives, dealer_lives);
        println!("Enter 1: to loose a life");
        println!("Enter 2: to quit");
        println!("Enter 3: to heal");

        let mut choice = String::new();
        std::io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => player_lives -= 1, //update the shell: first shell out
            "2" => break,
            "3" => player_lives += 1,
            _ => println!("Invalid choice!"),
        }
        player.set_lives(player_lives);
        
        if dealer_lives == 0 { 
            println!("!YOU WON!");
            break;
        }
        else if player_lives == 0 {
            println!("!YOU LOSE!");
            break;
        }
        else if shotgun.shells.is_empty(){
            println!("!GAME DRAW!")
        }
    }

    println!("Game Over!");
}