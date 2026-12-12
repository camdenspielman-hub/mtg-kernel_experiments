//! Rules tests for the December 2026 Standard top-10 lane w15:
//! Dimir Control and 4c Control.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::card_id_by_name;

const CARDS: &[&str] = &[
    "Break Under Pressure",
    "Feed the Cycle",
    "Georgiou, Terran Emperor",
    "Ni'Var Science Academy",
    "Nowhere to Run",
    "Pit of Offerings",
    "Terminal Criticism",
    "M.O.D.O.K.",
];

#[test]
fn w15_cards_are_registered() {
    for name in CARDS {
        assert!(card_id_by_name(name).is_some(), "{name}");
    }
}
