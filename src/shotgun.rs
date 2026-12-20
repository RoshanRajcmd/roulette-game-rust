use rand::seq::SliceRandom;
use rand::{Rng, RngExt};
use std::collections::VecDeque;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    Live,
    Blank,
}

impl fmt::Display for Shell {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Shell::Live => write!(f, "LIVE"),
            Shell::Blank => write!(f, "blank"),
        }
    }
}

#[derive(Default)]
pub struct Shotgun {
    shells: VecDeque<Shell>,
}

impl Shotgun {
    pub const MAX_HP: u8 = 4;
    /// Upper bound on shells in a single load (`2 * MAX_HP` live + 2 blank).
    #[cfg(test)]
    pub const MAX_SHELLS: u8 = 2 * Self::MAX_HP + 2;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn load(&mut self, live: u8, blank: u8, rng: &mut impl Rng) {
        self.shells.clear();
        for _ in 0..live {
            self.shells.push_back(Shell::Live);
        }
        for _ in 0..blank {
            self.shells.push_back(Shell::Blank);
        }
        self.shells.make_contiguous().shuffle(rng);
    }

    /// Load a gun sized for players with `max_hp` lives.
    ///
    /// - live shells: `2 * max_hp - 1` or `2 * max_hp`
    /// - blank shells: 1 or 2
    pub fn load_for_hp(&mut self, max_hp: u8, rng: &mut impl Rng) {
        let max_hp = max_hp.clamp(1, Self::MAX_HP);
        let live: u8 = rng.random_range((2 * max_hp - 1)..=(2 * max_hp));
        let blank: u8 = rng.random_range(1..=2);
        self.load(live, blank, rng);
    }

    pub fn fetch_counts(&self) -> (usize, usize) {
        let live = self.shells.iter().filter(|s| **s == Shell::Live).count();
        (live, self.remaining() - live)
    }

    pub fn fire(&mut self) -> Option<Shell> {
        self.shells.pop_front()
    }

    pub fn is_empty(&self) -> bool {
        self.shells.is_empty()
    }

    pub fn remaining(&self) -> usize {
        self.shells.len()
    }

    pub fn peek(&self) -> Option<Shell> {
        self.shells.front().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn load_counts_and_drain() {
        let mut rng = StdRng::seed_from_u64(0);
        let mut gun = Shotgun::new();
        gun.load(3, 2, &mut rng);
        assert_eq!(gun.fetch_counts(), (3, 2));
        assert_eq!(gun.remaining(), 5);
        for _ in 0..5 {
            assert!(gun.fire().is_some());
        }
        assert_eq!(gun.fire(), None);
        assert!(gun.is_empty());
    }

    #[test]
    fn load_for_hp_is_sized_to_the_hp() {
        let mut rng = StdRng::seed_from_u64(42);
        let mut gun = Shotgun::new();
        for hp in 1..=Shotgun::MAX_HP {
            for _ in 0..500 {
                gun.load_for_hp(hp, &mut rng);
                let (live, blank) = gun.fetch_counts();
                let hp = hp as usize;
                assert!(live >= 2 * hp - 1 && live <= 2 * hp, "hp {hp}: {live} live");
                assert!((1..=2).contains(&blank), "hp {hp}: {blank} blank");
                assert!(live + blank > hp);
                assert!(live + blank <= Shotgun::MAX_SHELLS as usize);
            }
        }
    }

    #[test]
    fn load_for_hp_covers_the_whole_range() {
        let mut rng = StdRng::seed_from_u64(3);
        let mut gun = Shotgun::new();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..2000 {
            gun.load_for_hp(4, &mut rng);
            seen.insert(gun.remaining());
        }
        assert_eq!(seen, [8, 9, 10].into_iter().collect());
    }

    #[test]
    fn same_seed_gives_same_order() {
        let mut a = Shotgun::new();
        let mut b = Shotgun::new();
        a.load(3, 3, &mut StdRng::seed_from_u64(5));
        b.load(3, 3, &mut StdRng::seed_from_u64(5));
        assert_eq!(a.shells, b.shells);
    }

    #[test]
    fn peek_does_not_consume() {
        let mut gun = Shotgun::new();
        gun.load(1, 0, &mut StdRng::seed_from_u64(0));
        assert_eq!(gun.peek(), Some(Shell::Live));
        assert_eq!(gun.remaining(), 1);
    }
}
