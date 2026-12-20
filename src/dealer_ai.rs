//! Dealer decision making.
//!
//! `decide` is a pure function: it looks at a read-only snapshot of what the
//! dealer is allowed to know and returns the single next action. No I/O and no
//! randomness, which makes every rule easy to unit test.

use crate::item::Item;
use crate::shotgun::Shell;

/// Everything the dealer knows when it has to make a decision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DealerView<'a> {
    pub lives: u8,
    pub max_lives: u8,
    pub player_lives: u8,
    pub items: &'a [Item],
    /// The current shell, if the dealer peeked at it with the Magnifying Glass.
    pub known_shell: Option<Shell>,
    /// Live shells still in the gun (public: shown when the gun is loaded).
    pub live_left: usize,
    /// Blank shells still in the gun (public: shown when the gun is loaded).
    pub blank_left: usize,
    pub saw_active: bool,
    pub player_cuffed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DealerAction {
    UseItem(Item),
    ShootPlayer,
    ShootSelf,
}

impl DealerView<'_> {
    fn has(&self, item: Item) -> bool {
        self.items.contains(&item)
    }

    /// The current shell, either remembered or deducible from the counts
    /// (e.g. only blanks left means the next shell must be blank).
    fn believed_shell(&self) -> Option<Shell> {
        self.known_shell
            .or(match (self.live_left, self.blank_left) {
                (0, blank) if blank > 0 => Some(Shell::Blank),
                (live, 0) if live > 0 => Some(Shell::Live),
                _ => None,
            })
    }
}

/// Choose the dealer's next action. Called repeatedly during the dealer's turn
/// until it returns a shooting action; every item rule is gated so an item is
/// only requested when it can actually be used, so the loop always terminates.
pub fn decide(view: &DealerView) -> DealerAction {
    // 1. Heal when hurt.
    if view.lives < view.max_lives && view.has(Item::Cigarettes) {
        return DealerAction::UseItem(Item::Cigarettes);
    }

    // 2. Cuff the player for a bonus turn.
    if !view.player_cuffed && view.has(Item::Handcuffs) {
        return DealerAction::UseItem(Item::Handcuffs);
    }

    match view.believed_shell() {
        // 3. Known live: saw it (if it can matter), then shoot the player.
        Some(Shell::Live) => {
            if view.has(Item::HandSaw) && !view.saw_active && view.player_lives >= 2 {
                DealerAction::UseItem(Item::HandSaw)
            } else {
                DealerAction::ShootPlayer
            }
        }
        // 4. Known blank: shoot self to keep the turn for free.
        Some(Shell::Blank) => DealerAction::ShootSelf,
        // 5. Unknown shell.
        None => {
            if view.has(Item::MagnifyingGlass) {
                return DealerAction::UseItem(Item::MagnifyingGlass);
            }
            let total = view.live_left + view.blank_left;
            let live_likely = view.live_left * 2 >= total;
            // Desperate (1 HP) and the odds favour a blank: eject for information.
            if view.lives == 1 && !live_likely && view.has(Item::Beer) && total > 1 {
                return DealerAction::UseItem(Item::Beer);
            }
            if live_likely || view.lives == 1 {
                DealerAction::ShootPlayer
            } else {
                DealerAction::ShootSelf
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base<'a>(items: &'a [Item]) -> DealerView<'a> {
        DealerView {
            lives: 3,
            max_lives: 3,
            player_lives: 3,
            items,
            known_shell: None,
            live_left: 2,
            blank_left: 2,
            saw_active: false,
            player_cuffed: false,
        }
    }

    #[test]
    fn heals_when_hurt() {
        let items = [Item::Cigarettes];
        let view = DealerView {
            lives: 1,
            ..base(&items)
        };
        assert_eq!(decide(&view), DealerAction::UseItem(Item::Cigarettes));
    }

    #[test]
    fn does_not_waste_cigarettes_at_full_health() {
        let items = [Item::Cigarettes];
        assert_ne!(
            decide(&base(&items)),
            DealerAction::UseItem(Item::Cigarettes)
        );
    }

    #[test]
    fn cuffs_player_once() {
        let items = [Item::Handcuffs];
        assert_eq!(
            decide(&base(&items)),
            DealerAction::UseItem(Item::Handcuffs)
        );
        let view = DealerView {
            player_cuffed: true,
            ..base(&items)
        };
        assert_ne!(decide(&view), DealerAction::UseItem(Item::Handcuffs));
    }

    #[test]
    fn peeks_when_shell_unknown() {
        let items = [Item::MagnifyingGlass];
        assert_eq!(
            decide(&base(&items)),
            DealerAction::UseItem(Item::MagnifyingGlass)
        );
    }

    #[test]
    fn does_not_peek_when_shell_already_known() {
        let items = [Item::MagnifyingGlass];
        let view = DealerView {
            known_shell: Some(Shell::Live),
            ..base(&items)
        };
        assert_eq!(decide(&view), DealerAction::ShootPlayer);
    }

    #[test]
    fn does_not_peek_when_shell_is_deducible() {
        let items = [Item::MagnifyingGlass];
        let view = DealerView {
            live_left: 0,
            blank_left: 2,
            ..base(&items)
        };
        assert_eq!(decide(&view), DealerAction::ShootSelf);
    }

    #[test]
    fn saws_then_shoots_known_live() {
        let items = [Item::HandSaw];
        let mut view = DealerView {
            known_shell: Some(Shell::Live),
            ..base(&items)
        };
        assert_eq!(decide(&view), DealerAction::UseItem(Item::HandSaw));
        view.saw_active = true;
        assert_eq!(decide(&view), DealerAction::ShootPlayer);
    }

    #[test]
    fn skips_saw_when_player_on_one_life() {
        let items = [Item::HandSaw];
        let view = DealerView {
            known_shell: Some(Shell::Live),
            player_lives: 1,
            ..base(&items)
        };
        assert_eq!(decide(&view), DealerAction::ShootPlayer);
    }

    #[test]
    fn shoots_self_on_known_blank() {
        let view = DealerView {
            known_shell: Some(Shell::Blank),
            ..base(&[])
        };
        assert_eq!(decide(&view), DealerAction::ShootSelf);
    }

    #[test]
    fn shoots_player_when_live_is_likely() {
        let view = DealerView {
            live_left: 3,
            blank_left: 1,
            ..base(&[])
        };
        assert_eq!(decide(&view), DealerAction::ShootPlayer);
    }

    #[test]
    fn shoots_self_when_blank_is_likely_and_healthy() {
        let view = DealerView {
            live_left: 1,
            blank_left: 3,
            ..base(&[])
        };
        assert_eq!(decide(&view), DealerAction::ShootSelf);
    }

    #[test]
    fn never_gambles_on_self_at_one_life() {
        let view = DealerView {
            lives: 1,
            live_left: 1,
            blank_left: 3,
            ..base(&[])
        };
        assert_eq!(decide(&view), DealerAction::ShootPlayer);
    }

    #[test]
    fn ejects_with_beer_when_desperate_and_odds_favour_blank() {
        let items = [Item::Beer];
        let view = DealerView {
            lives: 1,
            live_left: 1,
            blank_left: 3,
            ..base(&items)
        };
        assert_eq!(decide(&view), DealerAction::UseItem(Item::Beer));
    }

    #[test]
    fn healing_beats_everything_else() {
        let items = [Item::Handcuffs, Item::Cigarettes, Item::MagnifyingGlass];
        let view = DealerView {
            lives: 2,
            ..base(&items)
        };
        assert_eq!(decide(&view), DealerAction::UseItem(Item::Cigarettes));
    }
}
