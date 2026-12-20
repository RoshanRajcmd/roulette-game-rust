use std::fmt::{self, Formatter};

#[derive(Debug, Clone, Copy, PartialEq)]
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

    pub fn random() -> Item {
        Self::ALL[rand::random_range(0..Self::ALL.len())]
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
