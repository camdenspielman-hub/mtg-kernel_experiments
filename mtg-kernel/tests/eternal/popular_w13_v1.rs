//! Rules tests for the December 2026 Standard top-10 lane w13:
//! Azorius and Boros Momo, and Torch the Tower.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::card_id_by_name;

const CARDS: &[&str] = &[
    "Daydream",
    "Gleaming Bastion",
    "Momo, Friendly Flier",
    "Nurturing Pixie",
    "Springleaf Drum",
    "Starfield Shepherd",
    "Steamcore Scholar",
    "The Naked Time",
    "Torch the Tower",
    "Authority of the Consuls",
    "Sunspine Lynx",
    "Pyrrhic Strike",
];

#[test]
fn w13_cards_are_registered() {
    for name in CARDS {
        assert!(card_id_by_name(name).is_some(), "{name}");
    }
}
