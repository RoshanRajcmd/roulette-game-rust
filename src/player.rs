use crate::item::Item;

pub struct Player {
    name: String,
    lives: u8,
    max_lives: u8,
    inventory: Vec<Item>,
}

impl Player {
    const MAX_ITEMS: usize = 4;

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

    pub fn lose_lives(&mut self, amount: u8) {
        self.lives = self.lives.saturating_sub(amount);
    }

    pub fn lose_life(&mut self) {
        self.lose_lives(1);
    }

    pub fn heal(&mut self) {
        if self.lives < self.max_lives {
            self.lives += 1;
        }
    }

    pub fn add_item(&mut self, item: Item) -> bool {
        if self.inventory.len() < Self::MAX_ITEMS {
            self.inventory.push(item);
            true
        } else {
            false
        }
    }

    pub fn take_item(&mut self, index: usize) -> Option<Item> {
        if index < self.inventory.len() {
            Some(self.inventory.remove(index))
        } else {
            None
        }
    }

    pub fn items(&self) -> &[Item] {
        &self.inventory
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
    fn add_item_caps_at_max() {
        let mut p = Player::new("p".into(), 3);
        for _ in 0..Player::MAX_ITEMS {
            assert!(p.add_item(Item::Beer));
        }
        assert!(!p.add_item(Item::Beer));
        assert_eq!(p.items().len(), Player::MAX_ITEMS);
    }

    #[test]
    fn take_item_out_of_range_is_none() {
        let mut p = Player::new("p".into(), 3);
        assert_eq!(p.take_item(0), None);
    }

    #[test]
    fn take_item_removes_and_shifts() {
        let mut p = Player::new("p".into(), 3);
        p.add_item(Item::Beer);
        p.add_item(Item::HandSaw);
        assert_eq!(p.take_item(0), Some(Item::Beer));
        assert_eq!(p.items(), &[Item::HandSaw]);
    }

    #[test]
    fn lose_lives_floors_at_zero() {
        let mut p = Player::new("p".into(), 3);
        p.lose_lives(2);
        assert_eq!(p.get_lives(), 1);
        p.lose_lives(2);
        assert_eq!(p.get_lives(), 0);
    }

    #[test]
    fn lose_life_floors_at_zero() {
        let mut p = Player::new("p".into(), 1);
        p.lose_life();
        p.lose_life();
        assert_eq!(p.get_lives(), 0);
    }
}
