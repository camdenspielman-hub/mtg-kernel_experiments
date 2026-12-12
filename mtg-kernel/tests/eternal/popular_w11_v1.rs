//! Rules tests for the December 2026 Standard top-10 lane w11:
//! Mono-Green Landfall (and the shared Meltstrider's Resolve).
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::card_id_by_name;

const CARDS: &[&str] = &[
    "Ba Sing Se",
    "Demolition Field",
    "Earthbender Ascension",
    "Elven Passage",
    "Esper Origins",
    "Lumbering Worldwagon",
    "Mightform Harmonizer",
    "Mossborn Hydra",
    "Sapling Nursery",
    "Sazh's Chocobo",
    "Meltstrider's Resolve",
    "Pawpatch Formation",
    "Warg Tactics",
    "Treefolk Token",
];

#[test]
fn w11_cards_are_registered() {
    for name in CARDS {
        assert!(card_id_by_name(name).is_some(), "{name}");
    }
}
