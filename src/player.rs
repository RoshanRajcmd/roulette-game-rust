
use crate::item::Item;

pub struct Player {
    name: String,
    lives: u8,
    max_lives: u8,
    inventory: Vec<Item>,
}

impl Player {
    pub fn new(name: String, max_lives: u8) -> Self {
        Self {
            name,
            lives: max_lives,
            max_lives,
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
        if self.lives < self.max_lives {
            self.lives += 1;
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn new_stats_at_max() {
        assert_eq!(Player::new("p".into(), 4).get_lives(), 4);
    }

    #[test]
    fn heal_caps_at_max() {
        let mut p = Player::new("p".into(), 3);
        p.heal();
        assert_eq!(p.get_lives(), 3);
        p.lose_life();
        p.heal();
        assert_eq!(p.get_lives(), 3);
    }

    #[test]
    fn lose_life_floors_at_zero() {
        let mut p = Player::new("p".into(), 1);
        p.lose_life();
        p.lose_life();
        assert_eq!(p.get_lives(), 0);
    }
}