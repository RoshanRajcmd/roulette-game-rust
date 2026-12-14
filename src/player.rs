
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

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_lives(&self) -> u8 {
        self.lives
    }

    pub fn lose_life(&mut self) {
        if self.lives > 0 {
            self.lives -= 1;
        }
    }

    pub fn heal(&mut self) {
        if self.lives < 3 {
            self.lives += 1;
        }
    }
}
