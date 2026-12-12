//! The December 2026 Standard top-10 mainboards
//! (`data/standard_top10_202612_v1/decks.json`) in best-of-one games through
//! the public session. A deck is admitted once every mainboard card is Full;
//! the others are reported as pending.
#![cfg(feature = "popular-202612-fixtures")]

use crate::eternal_catalog_v1::{in_parallel, play_with_outside, Policy};
use mtg_kernel::card_def::{card_id_by_name, preflight_fully_supported_deck, CARD_DEFS};
use mtg_kernel::limited_session_v1::{CustomCardCountV1, CustomDeckV1};
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct DecksFile {
    schema: String,
    decks: Vec<DeckJson>,
}

#[derive(Deserialize)]
struct DeckJson {
    id: String,
    main: BTreeMap<String, u32>,
    sideboard: BTreeMap<String, u32>,
}

struct Admitted {
    id: String,
    deck: CustomDeckV1,
}

fn decks() -> Vec<DeckJson> {
    let file: DecksFile = serde_json::from_str(include_str!(
        "../../../data/standard_top10_202612_v1/decks.json"
    ))
    .unwrap();
    assert_eq!(file.schema, "standard_top10_decks/v1");
    assert_eq!(file.decks.len(), 10);
    for deck in &file.decks {
        assert_eq!(deck.main.values().sum::<u32>(), 60, "{}", deck.id);
        assert_eq!(deck.sideboard.values().sum::<u32>(), 15, "{}", deck.id);
    }
    file.decks
}

/// Mainboard cards that are not yet Full, by name.
fn pending(cards: &BTreeMap<String, u32>) -> Vec<&str> {
    cards
        .keys()
        .filter(|name| {
            card_id_by_name(name)
                .is_none_or(|id| !CARD_DEFS[usize::from(id)].has_full_support())
        })
        .map(String::as_str)
        .collect()
}

fn admitted() -> Vec<Admitted> {
    let mut admitted = Vec::new();
    for deck in decks() {
        let missing = pending(&deck.main);
        if !missing.is_empty() {
            println!("{}: pending {missing:?}", deck.id);
            continue;
        }
        let custom = CustomDeckV1 {
            cards: deck
                .main
                .iter()
                .map(|(name, &count)| CustomCardCountV1 {
                    name: name.clone(),
                    count,
                })
                .collect(),
            companion: None,
        };
        let (ids, companion) = custom
            .resolve_with_companion()
            .unwrap_or_else(|error| panic!("{}: {error}", deck.id));
        assert_eq!(ids.len(), 60, "{}", deck.id);
        assert_eq!(companion, None, "{}", deck.id);
        preflight_fully_supported_deck(&ids).unwrap_or_else(|error| panic!("{}: {error}", deck.id));
        println!("{}: admitted", deck.id);
        admitted.push(Admitted {
            id: deck.id,
            deck: custom,
        });
    }
    admitted
}

/// Every admitted deck plays a mirror and the next admitted deck, with the
/// ranked heuristic and a seeded uniform policy, to a natural end that replays
/// to the same transcript.
#[test]
fn standard_top10_admitted_decks_finish_and_replay() {
    let decks = admitted();
    // Dimir Midrange and Azorius Control were whole before the lanes began.
    assert!(decks.len() >= 2, "only {} admitted", decks.len());
    let mut games = Vec::new();
    for (index, first) in decks.iter().enumerate() {
        let second = &decks[(index + 1) % decks.len()];
        for (offset, opponent) in [first, second].into_iter().enumerate() {
            let seed = 0x5_7d10_2026_1200 + (2 * index + offset) as u64;
            for policy in [Policy::Ranked, Policy::Random(seed)] {
                games.push((first, opponent, seed, policy));
            }
        }
    }
    let outcomes = in_parallel(&games, |&(first, second, seed, policy)| {
        let play = || {
            play_with_outside(
                [first.deck.clone(), second.deck.clone()],
                None,
                seed,
                policy,
            )
        };
        let game = play();
        let replay = play();
        assert_eq!(
            game.transcript_sha256, replay.transcript_sha256,
            "{} / {} {seed} {policy:?}",
            first.id, second.id
        );
        assert_eq!(game.winner, replay.winner);
        game
    });
    let mut casts: BTreeMap<&str, usize> = BTreeMap::new();
    for (&(first, second, seed, policy), game) in games.iter().zip(outcomes) {
        println!(
            "{} / {} seed={seed} {policy:?} winner={:?} casts={:?} transcript_sha256={}",
            first.id, second.id, game.winner, game.casts_by_seat, game.transcript_sha256
        );
        *casts.entry(&first.id).or_default() += game.casts_by_seat[0];
        *casts.entry(&second.id).or_default() += game.casts_by_seat[1];
    }
    assert!(casts.values().all(|&n| n > 0), "{casts:?}");
}

/// The goal of lanes w11 to w16: every top-10 mainboard is Full.
#[test]
#[ignore = "enabled once lanes w11 to w16 land"]
fn standard_top10_every_mainboard_is_full() {
    let report: Vec<String> = decks()
        .iter()
        .filter_map(|deck| {
            let missing = pending(&deck.main);
            (!missing.is_empty()).then(|| format!("{}: {missing:?}", deck.id))
        })
        .collect();
    assert!(report.is_empty(), "{}", report.join("\n"));
}
