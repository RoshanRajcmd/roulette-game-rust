use rand::{Rng, RngExt};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    MagnifyingGlass,
    Beer,
    Handcuffs,
    HandSaw,
    Cigarettes,
}

impl Item {
    pub const ALL: [Item; 5] = [
        Item::MagnifyingGlass,
        Item::Beer,
        Item::Handcuffs,
        Item::HandSaw,
        Item::Cigarettes,
    ];

    pub fn random(rng: &mut impl Rng) -> Item {
        Self::ALL[rng.random_range(0..Self::ALL.len())]
    }
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let name = match self {
            Item::MagnifyingGlass => "Magnifying Glass",
            Item::Beer => "Beer",
            Item::Handcuffs => "Handcuffs",
            Item::HandSaw => "HandSaw",
            Item::Cigarettes => "Cigarettes",
        };
        write!(f, "{name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    #[test]
    fn display_names() {
        assert_eq!(Item::HandSaw.to_string(), "Hand Saw");
        assert_eq!(Item::MagnifyingGlass.to_string(), "Magnifying Glass");
    }

    #[test]
    fn random_is_deterministic_for_a_seed() {
        let mut a = StdRng::seed_from_u64(7);
        let mut b = StdRng::seed_from_u64(7);
        for _ in 0..20 {
            assert_eq!(Item::random(&mut a), Item::random(&mut b));
        }
    }

    #[test]
    fn random_eventually_yields_every_item() {
        let mut rng = StdRng::seed_from_u64(1);
        for item in Item::ALL {
            assert!((0..500).any(|_| Item::random(&mut rng) == item));
        }
    }
}
