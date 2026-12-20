use std::collections::VecDeque;
use rand::seq::SliceRandom;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shell {
    Live,
    Blank,
}

pub struct Shotgun {
    pub shells: VecDeque<Shell>,
}

impl Shotgun {
    const MAX_SHELLS: u8 = 5;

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
        // shuffle the shells after filling
        self.shells.make_contiguous().shuffle(&mut rand::rng())
    }

    pub fn load_random(&mut self){
        let shell_count: u8 = rand::random_range(1..=Self::MAX_SHELLS);
        let live_count: u8 = rand::random_range(1..=shell_count);
        self.load(live_count, shell_count - live_count);
    }

    pub fn fetch_counts(&self) -> (usize, usize) {
        let live = self.shells.iter().filter(|s| **s == Shell::Live).count();
        return (live, self.remaining() - live);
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

    pub fn peek(&self) -> Option<Shell> {
        self.shells.front().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_counts_and_drain() {
        let mut gun = Shotgun::new();
        gun.load(3, 2);
        assert_eq!(gun.fetch_counts(), (3, 2));
        assert_eq!(gun.remaining(), 5);
        for _ in 0..5 {
            assert!(gun.fire().is_some());
        }
        assert_eq!(gun.fire(), None);
        assert!(gun.is_empty());
    }

    #[test]
    fn load_random_in_bounds()
    {
        let mut gun = Shotgun::new();
        for _ in 0..100 {
            gun.load_random();
            let(live, blank) = gun.fetch_counts();
            assert!(live >= 1);
            assert!(live + blank <= 5);
        }
    }
}