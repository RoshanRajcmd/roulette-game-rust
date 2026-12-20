use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shell {
    Live,
    Blank,
}

pub struct Shotgun {
    pub shells: VecDeque<Shell>,
}

impl Shotgun {
    pub fn new() -> Self {
        Self {
            shells: VecDeque::new(),
        }
    }

    pub fn load(&mut self, live: u8, blank: u8) {
        self.shells.clear();
        for _ in 0..live {
            self.shells.push_back(Shell::Live);
        }
        for _ in 0..blank {
            self.shells.push_back(Shell::Blank);
        }
    }

    pub fn fire(&mut self) -> Option<Shell> {
        return self.shells.pop_front();
    }

    pub fn is_empty(&self) -> bool {
        return self.shells.is_empty();
    }

    pub fn remaining(&self) -> usize {
        return self.shells.len();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fires_in_order_then_none() {
        let mut gun = Shotgun::new();
        gun.load(1, 1);
        assert_eq!(gun.remaining(), 2);
        assert_eq!(gun.fire(), Some(Shell::Live));
        assert_eq!(gun.fire(), Some(Shell::Blank));
        assert_eq!(gun.fire(), None);
        assert!(gun.is_empty());
    }
}