//! Rules tests for the December 2026 Standard top-10 lane w12:
//! Selesnya Aggro counters, Gene Pollinator and The Ooze.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::card_id_by_name;

const CARDS: &[&str] = &[
    "Bejeweled Warg",
    "Gene Pollinator",
    "Guiding Hydra",
    "Michelangelo, Weirdness to 11",
    "Practiced Offense",
    "The Ooze",
    "Arachne, Psionic Weaver",
    "Leatherhead, Swamp Stalker",
    "Guerrilla Gorilla",
    "Mutagen Token",
];

#[test]
fn w12_cards_are_registered() {
    for name in CARDS {
        assert!(card_id_by_name(name).is_some(), "{name}");
    }
}
