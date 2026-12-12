//! Rules tests for the December 2026 Standard top-10 lane w16:
//! Dimir Reanimator.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::card_id_by_name;

const CARDS: &[&str] = &[
    "Deceit",
    "Theorix Charm",
    "Uldaros Theorix",
    "Winternight Stories",
    "Doomsday Excruciator",
];

#[test]
fn w16_cards_are_registered() {
    for name in CARDS {
        assert!(card_id_by_name(name).is_some(), "{name}");
    }
}
