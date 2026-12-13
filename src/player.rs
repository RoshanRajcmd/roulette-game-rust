use crate::item::Item;

pub struct Player {
    name: String,
    lives: u8,
    inventory: Vec<Item>,
}

impl Player {
    pub fn new(name: String) -> Self {
        Self {
            name,
            lives: 3,
            inventory: Vec::new(),
        }
    }

    pub fn get_lives(&self) -> u8 {
        return self.lives;
    } 

    pub fn set_lives(&mut self,  new_lives: u8){
        self.lives = new_lives;
    }
}