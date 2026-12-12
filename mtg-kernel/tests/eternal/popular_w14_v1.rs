//! Rules tests for the December 2026 Standard top-10 lane w14:
//! Jund Sacrifice.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::card_id_by_name;

const CARDS: &[&str] = &[
    "Biotech Specialist",
    "Greedy Freebooter",
    "Lively Dirge",
    "Obsessive Pursuit",
    "Q, Stacking the Deck",
    "Smaug the Magnificent",
    "The Sackville-Bagginses",
    "Umbral Collar Zealot",
    "Witherbloom Charm",
    "Chandra, Spark Hunter",
    "Wolverine, Fierce Fighter",
    "Test of Courage",
    "Lander Token",
    "Vehicle Token",
];

#[test]
fn w14_cards_are_registered() {
    for name in CARDS {
        assert!(card_id_by_name(name).is_some(), "{name}");
    }
}
