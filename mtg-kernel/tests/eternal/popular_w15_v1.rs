//! Rules tests for the December 2026 Standard top-10 lane w15:
//! Dimir Control and 4c Control.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::{card_id_by_name, CardCapability, Keywords, CARD_DEFS};
use mtg_kernel::engine::{self, Action, CostKind, Decision};
use mtg_kernel::event::{self, ProposedEvent};
use mtg_kernel::ids::{ObjectId, PlayerId};
use mtg_kernel::mana::ManaColor;
use mtg_kernel::popular_w15_v1::exiled_with_pit;
use mtg_kernel::standard_legends_v1::SkrelvGrantV1;
use mtg_kernel::state::{GameObject, GameState, ObjectStateV4, Step, Target, Zone};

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

const P0: PlayerId = PlayerId::P0;
const P1: PlayerId = PlayerId::P1;

#[test]
fn w15_cards_are_registered() {
    for name in CARDS {
        assert!(card_id_by_name(name).is_some(), "{name}");
    }
}

fn id(name: &str) -> u16 {
    card_id_by_name(name).unwrap_or_else(|| panic!("{name}"))
}

fn game(library: &[&str]) -> GameState {
    let ids: Vec<u16> = library.iter().map(|name| id(name)).collect();
    let mut state = GameState::new_from_libraries(
        &ids,
        &ids,
        |id| CARD_DEFS[id as usize].object_name.into(),
        0x5046_0000_0000 + 0x3315,
    );
    state.active_player = P0;
    state.priority_player = P0;
    state.step = Step::Main1;
    state
}

fn plains() -> GameState {
    game(&["Plains"; 20])
}

fn put(state: &mut GameState, player: PlayerId, name: &str, zone: Zone) -> ObjectId {
    let card_def = id(name);
    let object = state.objects.push(GameObject {
        card_def,
        name: CARD_DEFS[card_def as usize].object_name.into(),
        owner: player,
        controller: player,
        zone,
        tapped: false,
        summoning_sick: false,
        damage: 0,
        counters: Default::default(),
        attachments: Vec::new(),
        v4: ObjectStateV4::from_card_def(card_def),
        spell_copy_origin: None,
        plotted_turn: None,
        zone_change_count: 0,
    });
    let seat = &mut state.players[player.index()];
    match zone {
        Zone::Hand => seat.hand.push(object),
        Zone::Battlefield => seat.battlefield.push(object),
        Zone::Graveyard => seat.graveyard.push(object),
        Zone::Exile => state.exile.push(object),
        Zone::Library => seat.library.insert(0, object),
        _ => panic!("helper zone"),
    }
    object
}

/// Moves `object` through the event pipeline (a real zone change: a new
/// incarnation, entry triggers and loyalty on entering).
fn move_to(state: &mut GameState, object: ObjectId, to: Zone) {
    event::propose_and_commit(state, ProposedEvent::zone_change(object, to));
    assert_eq!(zone(state, object), to);
}

fn pool(state: &mut GameState, player: PlayerId, colored: &[ManaColor], colorless: u8) {
    let pool = &mut state.players[player.index()].mana_pool;
    for color in colored {
        pool[color.pool_index()] += 1;
    }
    pool[ManaColor::C.pool_index()] += colorless;
}

fn mana(state: &GameState, player: PlayerId, color: ManaColor) -> u8 {
    state.players[player.index()].mana_pool[color.pool_index()]
}

fn zone(state: &GameState, object: ObjectId) -> Zone {
    state.objects.get(object).zone
}

fn next(state: &mut GameState) -> Decision {
    let decision = engine::advance_until_decision(state);
    assert!(
        !matches!(decision, Decision::Halted { .. }),
        "{decision:?}\nstack: {:#?}\npending triggers: {:#?}",
        state.stack,
        state.engine.pending_triggers
    );
    decision
}

fn act(state: &mut GameState, action: Action) {
    // The answer replies to the decision the driver issues for this world.
    let _ = engine::advance_until_decision(state);
    engine::step(state, action.clone()).unwrap_or_else(|error| panic!("{action:?}: {error}"));
}

fn settle(state: &mut GameState) -> Option<Decision> {
    for _ in 0..200 {
        match next(state) {
            Decision::OrderTriggers { pending, .. } => {
                act(state, Action::OrderTriggers((0..pending.len()).collect()))
            }
            Decision::CastSpellOrPass { .. }
                if state.stack.is_empty() && state.engine.pending_triggers.is_empty() =>
            {
                return None
            }
            Decision::CastSpellOrPass { .. } => act(state, Action::Pass),
            other => return Some(other),
        }
    }
    panic!("did not settle");
}

fn settled(state: &mut GameState) {
    if let Some(other) = settle(state) {
        panic!("unexpected choice: {other:?}");
    }
}

fn priority(state: &mut GameState) -> (Vec<ObjectId>, Vec<(ObjectId, u8)>) {
    match next(state) {
        Decision::CastSpellOrPass {
            castable_spells,
            activatable_abilities,
            ..
        } => (castable_spells, activatable_abilities),
        other => panic!("expected priority, got {other:?}"),
    }
}

fn castable(state: &mut GameState, spell: ObjectId) -> bool {
    priority(state).0.contains(&spell)
}

fn choose_target(state: &mut GameState, target: Target) {
    match next(state) {
        Decision::ChooseTargets { legal_targets, .. } => {
            assert!(
                legal_targets.contains(&target),
                "{target:?} not in {legal_targets:?}"
            );
            act(state, Action::ChooseTarget(target));
        }
        other => panic!("expected targets, got {other:?}"),
    }
}

/// Casts `spell`, answering each target prompt from `targets` in order.
fn cast(state: &mut GameState, spell: ObjectId, targets: &[Target]) {
    assert!(
        castable(state, spell),
        "{} not castable",
        state.objects.get(spell).name
    );
    act(state, Action::CastSpell(spell));
    for target in targets {
        choose_target(state, *target);
    }
}

/// The legal targets the first target prompt of casting `spell` offers;
/// the cast is then abandoned with the state restored.
fn cast_targets(state: &GameState, spell: ObjectId) -> Vec<Target> {
    let mut probe = state.clone();
    assert!(castable(&mut probe, spell));
    act(&mut probe, Action::CastSpell(spell));
    match next(&mut probe) {
        Decision::ChooseTargets { legal_targets, .. } => legal_targets,
        other => panic!("expected targets, got {other:?}"),
    }
}

/// Plays `name` from P0's hand as the turn's land drop.
fn play(state: &mut GameState, name: &str) -> ObjectId {
    let land = put(state, P0, name, Zone::Hand);
    priority(state);
    engine::step(state, Action::PlayLand(land)).unwrap();
    assert_eq!(zone(state, land), Zone::Battlefield);
    land
}

fn untap(state: &mut GameState, object: ObjectId) {
    state.objects.get_mut(object).tapped = false;
}

#[test]
fn w15_batch_one_definitions_are_full() {
    for name in [
        "Break Under Pressure",
        "Ni'Var Science Academy",
        "Pit of Offerings",
    ] {
        let def = &CARD_DEFS[id(name) as usize];
        assert_eq!(def.capability, CardCapability::Full, "{name}");
    }
    assert!(CARD_DEFS[id("Pit of Offerings") as usize].enters_battlefield_tapped);
    assert!(!CARD_DEFS[id("Ni'Var Science Academy") as usize].enters_battlefield_tapped);
}

// ---------------------------------------------------------------------------
// Break Under Pressure
// ---------------------------------------------------------------------------

fn break_under_pressure(state: &mut GameState) -> ObjectId {
    let spell = put(state, P0, "Break Under Pressure", Zone::Hand);
    pool(state, P0, &[ManaColor::B], 2);
    spell
}

#[test]
fn break_under_pressure_targets_only_an_opponent() {
    let mut state = plains();
    put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    let spell = break_under_pressure(&mut state);
    assert_eq!(cast_targets(&state, spell), vec![Target::Player(P1)]);
}

#[test]
fn break_under_pressure_sacrifices_the_greatest_mana_value_creature_and_gains_two() {
    let mut state = plains();
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    let mongrel = put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    let own_specter = put(&mut state, P0, "Hypnotic Specter", Zone::Battlefield);
    let spell = break_under_pressure(&mut state);
    cast(&mut state, spell, &[Target::Player(P1)]);
    settled(&mut state);
    assert_eq!(zone(&state, specter), Zone::Graveyard);
    assert_eq!(zone(&state, elves), Zone::Battlefield);
    // The caster's own permanents are untouched.
    assert_eq!(zone(&state, mongrel), Zone::Battlefield);
    assert_eq!(zone(&state, own_specter), Zone::Battlefield);
    assert_eq!(zone(&state, spell), Zone::Graveyard);
    assert_eq!(state.players[0].life, 22);
    assert_eq!(state.players[1].life, 20);
}

#[test]
fn break_under_pressure_counts_planeswalkers_and_the_opponent_breaks_ties() {
    // A planeswalker with the greatest mana value is the only candidate.
    let mut state = plains();
    let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    let karn = put(&mut state, P1, "Karn, the Great Creator", Zone::Hand);
    move_to(&mut state, karn, Zone::Battlefield);
    let spell = break_under_pressure(&mut state);
    cast(&mut state, spell, &[Target::Player(P1)]);
    settled(&mut state);
    assert_eq!(zone(&state, karn), Zone::Graveyard);
    assert_eq!(zone(&state, specter), Zone::Battlefield);
    assert_eq!(state.players[0].life, 22);

    // A creature and a planeswalker tied at three: the sacrificing opponent
    // chooses which.
    for pick_planeswalker in [true, false] {
        let mut state = plains();
        let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
        let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
        let liliana = put(&mut state, P1, "Liliana of the Veil", Zone::Hand);
        move_to(&mut state, liliana, Zone::Battlefield);
        let spell = break_under_pressure(&mut state);
        cast(&mut state, spell, &[Target::Player(P1)]);
        let choice = settle(&mut state).expect("the tie is the opponent's choice");
        let Decision::ChooseEffectTargets {
            player,
            legal_targets,
            ..
        } = choice
        else {
            panic!("expected a sacrifice choice, got {choice:?}");
        };
        assert_eq!(player, P1);
        assert_eq!(legal_targets.len(), 2, "{legal_targets:?}");
        assert!(legal_targets.contains(&Target::Object(specter)));
        assert!(legal_targets.contains(&Target::Object(liliana)));
        let pick = if pick_planeswalker { liliana } else { specter };
        let keep = if pick_planeswalker { specter } else { liliana };
        act(&mut state, Action::ChooseEffectTarget(Target::Object(pick)));
        settled(&mut state);
        assert_eq!(zone(&state, pick), Zone::Graveyard);
        assert_eq!(zone(&state, keep), Zone::Battlefield);
        assert_eq!(zone(&state, elves), Zone::Battlefield);
        assert_eq!(state.players[0].life, 22);
    }
}

#[test]
fn break_under_pressure_still_gains_two_when_the_opponent_has_nothing_to_sacrifice() {
    let mut state = plains();
    let land = put(&mut state, P1, "Swamp", Zone::Battlefield);
    let mongrel = put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    let spell = break_under_pressure(&mut state);
    cast(&mut state, spell, &[Target::Player(P1)]);
    settled(&mut state);
    assert_eq!(zone(&state, land), Zone::Battlefield);
    assert_eq!(zone(&state, mongrel), Zone::Battlefield);
    assert_eq!(state.players[0].life, 22);
}

// ---------------------------------------------------------------------------
// Ni'Var Science Academy
// ---------------------------------------------------------------------------

const NIVAR: &str = "Ni'Var Science Academy";

#[test]
fn nivar_enters_tapped_without_two_other_lands_and_does_not_trigger() {
    let mut state = plains();
    put(&mut state, P0, "Island", Zone::Battlefield);
    // An opponent's lands do not count.
    put(&mut state, P1, "Island", Zone::Battlefield);
    put(&mut state, P1, "Island", Zone::Battlefield);
    put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    let academy = play(&mut state, NIVAR);
    assert!(state.objects.get(academy).tapped);
    assert!(state.engine.pending_triggers.is_empty());
    settled(&mut state);
    assert!(state.stack.is_empty());
}

#[test]
fn nivar_entering_untapped_grants_flying_to_target_creature() {
    let mut state = plains();
    put(&mut state, P0, "Island", Zone::Battlefield);
    put(&mut state, P0, "Swamp", Zone::Battlefield);
    let mongrel = put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let academy = play(&mut state, NIVAR);
    assert!(!state.objects.get(academy).tapped);
    match next(&mut state) {
        Decision::ChooseTriggerMode {
            player,
            source,
            mode_count,
            legal_modes,
        } => {
            assert_eq!((player, source, mode_count), (P0, academy, 2));
            assert_eq!(legal_modes, vec![0, 1]);
        }
        other => panic!("expected the entry mode, got {other:?}"),
    }
    act(&mut state, Action::ChooseTriggerMode(0));
    // Any creature is a legal target, not just the controller's.
    match next(&mut state) {
        Decision::ChooseTargets { legal_targets, .. } => {
            assert!(legal_targets.contains(&Target::Object(mongrel)));
            assert!(legal_targets.contains(&Target::Object(elves)));
            assert!(!legal_targets.contains(&Target::Object(academy)));
        }
        other => panic!("expected targets, got {other:?}"),
    }
    act(&mut state, Action::ChooseTarget(Target::Object(mongrel)));
    settled(&mut state);
    assert!(engine::has_effective_keyword(
        &state,
        mongrel,
        Keywords::FLYING
    ));
    assert!(!engine::has_effective_keyword(
        &state,
        elves,
        Keywords::FLYING
    ));
}

#[test]
fn nivar_flying_mode_does_nothing_when_its_target_leaves() {
    let mut state = plains();
    put(&mut state, P0, "Island", Zone::Battlefield);
    put(&mut state, P0, "Swamp", Zone::Battlefield);
    let mongrel = put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    play(&mut state, NIVAR);
    act(&mut state, Action::ChooseTriggerMode(0));
    choose_target(&mut state, Target::Object(mongrel));
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    // Leaves and returns: a new object the trigger no longer targets.
    move_to(&mut state, mongrel, Zone::Graveyard);
    move_to(&mut state, mongrel, Zone::Battlefield);
    settled(&mut state);
    assert!(state.stack.is_empty());
    assert!(!engine::has_effective_keyword(
        &state,
        mongrel,
        Keywords::FLYING
    ));
}

#[test]
fn nivar_entering_untapped_can_surveil_one() {
    for to_graveyard in [true, false] {
        let mut state = plains();
        put(&mut state, P0, "Island", Zone::Battlefield);
        put(&mut state, P0, "Swamp", Zone::Battlefield);
        let top = put(&mut state, P0, "Lightning Bolt", Zone::Library);
        play(&mut state, NIVAR);
        // With no creature on the battlefield only the surveil mode is legal.
        match next(&mut state) {
            Decision::ChooseTriggerMode { legal_modes, .. } => {
                assert_eq!(legal_modes, vec![1]);
            }
            other => panic!("expected the entry mode, got {other:?}"),
        }
        act(&mut state, Action::ChooseTriggerMode(1));
        match settle(&mut state) {
            Some(Decision::ChooseEffectOption {
                player,
                option_count,
                ..
            }) => assert_eq!((player, option_count), (P0, 2)),
            other => panic!("expected the surveil choice, got {other:?}"),
        }
        act(
            &mut state,
            Action::ChooseEffectOption(u16::from(to_graveyard)),
        );
        settled(&mut state);
        if to_graveyard {
            assert_eq!(zone(&state, top), Zone::Graveyard);
        } else {
            assert_eq!(zone(&state, top), Zone::Library);
            assert_eq!(state.players[0].library[0], top);
        }
    }
}

#[test]
fn nivar_put_onto_the_battlefield_tapped_does_not_trigger() {
    let mut state = plains();
    put(&mut state, P0, "Island", Zone::Battlefield);
    put(&mut state, P0, "Swamp", Zone::Battlefield);
    put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    let academy = put(&mut state, P0, NIVAR, Zone::Hand);
    event::propose_and_commit(
        &mut state,
        ProposedEvent::zone_change_to_battlefield_tapped(academy),
    );
    assert_eq!(zone(&state, academy), Zone::Battlefield);
    assert!(state.objects.get(academy).tapped);
    settled(&mut state);
    assert!(state.stack.is_empty());
}

#[test]
fn nivar_taps_for_blue() {
    let mut state = plains();
    let academy = put(&mut state, P0, NIVAR, Zone::Battlefield);
    act(&mut state, Action::ActivateManaAbility(academy));
    assert_eq!(mana(&state, P0, ManaColor::U), 1);
    assert!(state.objects.get(academy).tapped);
}

// ---------------------------------------------------------------------------
// Pit of Offerings
// ---------------------------------------------------------------------------

const PIT: &str = "Pit of Offerings";

/// Plays Pit of Offerings and targets `targets` with its entry trigger,
/// finishing early when fewer than three are chosen. The trigger is left on
/// the stack.
fn pit_with_targets(state: &mut GameState, targets: &[ObjectId]) -> ObjectId {
    let pit = play(state, PIT);
    assert!(
        state.objects.get(pit).tapped,
        "Pit of Offerings enters tapped"
    );
    for (index, target) in targets.iter().enumerate() {
        match next(state) {
            Decision::ChooseTargets {
                player,
                spell,
                remaining,
                legal_targets,
                can_finish,
            } => {
                assert_eq!((player, spell), (P0, pit));
                assert_eq!(remaining as usize, 3 - index);
                assert!(can_finish, "up to three");
                assert!(
                    legal_targets.contains(&Target::Object(*target)),
                    "{target:?} not in {legal_targets:?}"
                );
            }
            other => panic!("expected Pit targets, got {other:?}"),
        }
        act(state, Action::ChooseTarget(Target::Object(*target)));
    }
    if targets.len() < 3 {
        match next(state) {
            Decision::ChooseTargets { can_finish, .. } => assert!(can_finish),
            other => panic!("expected Pit targets, got {other:?}"),
        }
        act(state, Action::FinishEffectSelection);
    }
    priority(state);
    assert_eq!(state.stack.len(), 1);
    pit
}

/// Whether Pit can tap for `color` right now (probed on a clone). A source
/// with a single available color uses `ActivateManaAbility`; one with several
/// names the color.
fn pit_makes(state: &GameState, pit: ObjectId, color: ManaColor) -> bool {
    let mut probe = state.clone();
    untap(&mut probe, pit);
    let _ = engine::advance_until_decision(&mut probe);
    let before = mana(&probe, P0, color);
    let named = engine::step(&mut probe, Action::ActivateManaAbilityChoice(pit, color));
    if named.is_err() {
        if color != ManaColor::C
            || engine::step(&mut probe, Action::ActivateManaAbility(pit)).is_err()
        {
            return false;
        }
    }
    assert_eq!(mana(&probe, P0, color), before + 1);
    assert!(probe.objects.get(pit).tapped);
    true
}

const COLORS: [ManaColor; 5] = [
    ManaColor::W,
    ManaColor::U,
    ManaColor::B,
    ManaColor::R,
    ManaColor::G,
];

fn pit_colors(state: &GameState, pit: ObjectId) -> Vec<ManaColor> {
    COLORS
        .into_iter()
        .filter(|color| pit_makes(state, pit, *color))
        .collect()
}

#[test]
fn pit_of_offerings_exiles_up_to_three_cards_from_any_graveyards() {
    let mut state = plains();
    let bolt = put(&mut state, P1, "Lightning Bolt", Zone::Graveyard);
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Graveyard);
    let specter = put(&mut state, P0, "Hypnotic Specter", Zone::Graveyard);
    let plains_card = put(&mut state, P0, "Plains", Zone::Graveyard);
    let pit = pit_with_targets(&mut state, &[bolt, plains_card, elves]);
    settled(&mut state);
    for card in [bolt, elves, plains_card] {
        assert_eq!(zone(&state, card), Zone::Exile);
        assert_eq!(exiled_with_pit(&state, card), Some(pit));
    }
    assert_eq!(zone(&state, specter), Zone::Graveyard);
    // {T}: Add {C} always; the colored ability only names the exiled
    // cards' colors (the colorless Plains adds none).
    assert!(pit_makes(&state, pit, ManaColor::C));
    assert_eq!(pit_colors(&state, pit), vec![ManaColor::R, ManaColor::G]);
}

#[test]
fn pit_of_offerings_may_target_nothing() {
    // Empty graveyards: the trigger still goes on the stack without targets.
    let mut state = plains();
    let pit = pit_with_targets(&mut state, &[]);
    settled(&mut state);
    assert!(pit_makes(&state, pit, ManaColor::C));
    assert!(pit_colors(&state, pit).is_empty());

    // Cards available, but the controller chooses none.
    let mut state = plains();
    let bolt = put(&mut state, P1, "Lightning Bolt", Zone::Graveyard);
    let pit = pit_with_targets(&mut state, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, bolt), Zone::Graveyard);
    assert!(pit_colors(&state, pit).is_empty());
}

#[test]
fn pit_of_offerings_skips_a_target_that_left_the_graveyard() {
    let mut state = plains();
    let bolt = put(&mut state, P1, "Lightning Bolt", Zone::Graveyard);
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Graveyard);
    let pit = pit_with_targets(&mut state, &[bolt, elves]);
    // The Bolt leaves and returns: a new object, no longer the target.
    move_to(&mut state, bolt, Zone::Hand);
    move_to(&mut state, bolt, Zone::Graveyard);
    settled(&mut state);
    assert_eq!(zone(&state, bolt), Zone::Graveyard);
    assert_eq!(zone(&state, elves), Zone::Exile);
    assert_eq!(exiled_with_pit(&state, elves), Some(pit));
    assert_eq!(pit_colors(&state, pit), vec![ManaColor::G]);
}

#[test]
fn pit_of_offerings_colors_follow_the_linked_exiled_cards() {
    let mut state = plains();
    let bolt = put(&mut state, P1, "Lightning Bolt", Zone::Graveyard);
    let specter = put(&mut state, P0, "Hypnotic Specter", Zone::Graveyard);
    let pit = pit_with_targets(&mut state, &[bolt, specter]);
    settled(&mut state);
    assert_eq!(pit_colors(&state, pit), vec![ManaColor::B, ManaColor::R]);

    // A card exiled some other way is not linked to Pit.
    let unlinked = put(&mut state, P1, "Llanowar Elves", Zone::Exile);
    assert_eq!(exiled_with_pit(&state, unlinked), None);
    assert_eq!(pit_colors(&state, pit), vec![ManaColor::B, ManaColor::R]);

    // A linked card that leaves exile takes its color with it, even if it
    // is exiled again later.
    move_to(&mut state, specter, Zone::Graveyard);
    move_to(&mut state, specter, Zone::Exile);
    assert_eq!(exiled_with_pit(&state, specter), None);
    assert_eq!(pit_colors(&state, pit), vec![ManaColor::R]);

    // Actually tapping for the linked color.
    untap(&mut state, pit);
    act(
        &mut state,
        Action::ActivateManaAbilityChoice(pit, ManaColor::R),
    );
    assert_eq!(mana(&state, P0, ManaColor::R), 1);
    assert!(state.objects.get(pit).tapped);
}

#[test]
fn pit_of_offerings_forgets_its_cards_after_changing_zones() {
    let mut state = plains();
    let bolt = put(&mut state, P1, "Lightning Bolt", Zone::Graveyard);
    let pit = pit_with_targets(&mut state, &[bolt]);
    settled(&mut state);
    assert_eq!(pit_colors(&state, pit), vec![ManaColor::R]);

    // The land leaves and returns as a new object: no cards were exiled
    // with this one.
    move_to(&mut state, pit, Zone::Hand);
    move_to(&mut state, pit, Zone::Battlefield);
    match settle(&mut state) {
        Some(Decision::ChooseTargets { can_finish, .. }) => {
            assert!(can_finish);
            act(&mut state, Action::FinishEffectSelection);
        }
        other => panic!("expected the new entry trigger's targets, got {other:?}"),
    }
    settled(&mut state);
    assert_eq!(zone(&state, bolt), Zone::Exile);
    assert_eq!(exiled_with_pit(&state, bolt), None);
    assert!(pit_colors(&state, pit).is_empty());
    assert!(pit_makes(&state, pit, ManaColor::C));
}

#[test]
fn pit_of_offerings_leaving_before_its_trigger_resolves_exiles_unlinked() {
    let mut state = plains();
    let bolt = put(&mut state, P1, "Lightning Bolt", Zone::Graveyard);
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Graveyard);
    let pit = pit_with_targets(&mut state, &[bolt, elves]);
    move_to(&mut state, pit, Zone::Graveyard);
    settled(&mut state);
    for card in [bolt, elves] {
        assert_eq!(zone(&state, card), Zone::Exile);
        assert_eq!(exiled_with_pit(&state, card), None);
        assert!(state.objects.get(card).v4.exiled_by.is_none());
    }
}

// ---------------------------------------------------------------------------
// Batch two: turn helpers
// ---------------------------------------------------------------------------

fn first_answer(decision: Decision) -> Action {
    match decision {
        Decision::ChooseTargets { legal_targets, .. } => Action::ChooseTarget(legal_targets[0]),
        Decision::ChooseEffectTargets {
            can_finish: true, ..
        } => Action::FinishEffectSelection,
        Decision::ChooseEffectTargets { legal_targets, .. } => {
            Action::ChooseEffectTarget(legal_targets[0])
        }
        Decision::ChooseEffectOption { .. } => Action::ChooseEffectOption(0),
        Decision::ChooseEffectBoolean { .. } => Action::ChooseEffectBoolean(false),
        Decision::ChooseCostTargets { candidates, .. } => Action::ChooseCostTarget(candidates[0]),
        Decision::ChooseSpellMode { legal_modes, .. } => Action::ChooseSpellMode(legal_modes[0]),
        Decision::ChooseTriggerMode { legal_modes, .. } => {
            Action::ChooseTriggerMode(legal_modes[0])
        }
        Decision::Discard { count, choices, .. } => {
            Action::Discard(choices.into_iter().take(count as usize).collect())
        }
        other => panic!("unexpected choice: {other:?}"),
    }
}

/// Passes and answers with defaults until `stop` holds after a decision is
/// issued.
fn run_until(state: &mut GameState, stop: impl Fn(&GameState) -> bool) {
    for _ in 0..2000 {
        let decision = next(state);
        if stop(state) {
            return;
        }
        let action = match decision {
            Decision::CastSpellOrPass { .. } => Action::Pass,
            Decision::DeclareAttackers { .. } => Action::DeclareAttackers(Vec::new()),
            Decision::DeclareBlockers { .. } => Action::DeclareBlockers(Vec::new()),
            Decision::OrderTriggers { pending, .. } => {
                Action::OrderTriggers((0..pending.len()).collect())
            }
            other => first_answer(other),
        };
        act(state, action);
    }
    panic!("did not reach target state");
}

/// Advances to the next turn's first main phase.
fn to_next_turn(state: &mut GameState) {
    let turn = state.turn;
    let active = state.active_player;
    run_until(state, |s| {
        (s.turn != turn || s.active_player != active) && s.step == Step::Main1
    });
}

/// `player`'s battlefield permanents named `name`.
fn named(state: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    state.players[player.index()]
        .battlefield
        .iter()
        .copied()
        .filter(|&object| CARD_DEFS[state.objects.get(object).card_def as usize].name == name)
        .collect()
}

/// Puts Lightning Bolt in `player`'s hand with {R} to cast it.
fn bolt(state: &mut GameState, player: PlayerId) -> ObjectId {
    let bolt = put(state, player, "Lightning Bolt", Zone::Hand);
    pool(state, player, &[ManaColor::R], 0);
    bolt
}

#[test]
fn w15_batch_two_definitions_are_full() {
    for name in [
        "Feed the Cycle",
        "Nowhere to Run",
        "Georgiou, Terran Emperor",
    ] {
        let def = &CARD_DEFS[id(name) as usize];
        assert_eq!(def.capability, CardCapability::Full, "{name}");
    }
    // One mode per additional cost; no printed additional cost of its own.
    let feed = &CARD_DEFS[id("Feed the Cycle") as usize];
    assert!(feed.mode2.is_some() && feed.mode3.is_some());
    assert!(feed.additional_cost.is_none());
    assert!(CARD_DEFS[id("Nowhere to Run") as usize]
        .keywords
        .has(Keywords::FLASH));
    // The sideboard-only cards stay out of scope.
    for name in ["Terminal Criticism", "M.O.D.O.K."] {
        let def = &CARD_DEFS[id(name) as usize];
        assert_eq!(def.capability, CardCapability::NoEffect, "{name}");
    }
}

// ---------------------------------------------------------------------------
// Feed the Cycle
// ---------------------------------------------------------------------------

const FEED: &str = "Feed the Cycle";

fn swamps() -> GameState {
    game(&["Swamp"; 20])
}

fn pool_total(state: &GameState, player: PlayerId) -> u32 {
    state.players[player.index()]
        .mana_pool
        .iter()
        .map(|&amount| u32::from(amount))
        .sum()
}

/// Feed the Cycle in P0's hand with {1}{B}, plus `extra_black` more {B}.
fn feed(state: &mut GameState, extra_black: bool) -> ObjectId {
    let spell = put(state, P0, FEED, Zone::Hand);
    let colored: &[ManaColor] = if extra_black {
        &[ManaColor::B, ManaColor::B]
    } else {
        &[ManaColor::B]
    };
    pool(state, P0, colored, 1);
    spell
}

/// The printed modes the cast of `spell` offers (probed on a clone): `None`
/// when the cast goes straight to its targets (one payable cost).
fn feed_modes(state: &GameState, spell: ObjectId) -> Option<Vec<u8>> {
    let mut probe = state.clone();
    assert!(castable(&mut probe, spell));
    act(&mut probe, Action::CastSpell(spell));
    match next(&mut probe) {
        Decision::ChooseSpellMode {
            player,
            mode_count,
            legal_modes,
            ..
        } => {
            assert_eq!((player, mode_count), (P0, 3));
            Some(legal_modes)
        }
        Decision::ChooseTargets { .. } => None,
        other => panic!("expected a mode or targets, got {other:?}"),
    }
}

#[test]
fn feed_the_cycle_pays_b_when_it_cannot_forage() {
    let mut state = swamps();
    let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    // {1}{B} alone pays no additional cost: no graveyard, no Food.
    let spell = feed(&mut state, false);
    assert!(!castable(&mut state, spell));
    pool(&mut state, P0, &[ManaColor::B], 0);
    // Only "pay {B}" is payable, so no mode prompt.
    assert_eq!(feed_modes(&state, spell), None);
    cast(&mut state, spell, &[Target::Object(specter)]);
    settled(&mut state);
    assert_eq!(zone(&state, specter), Zone::Graveyard);
    assert_eq!(zone(&state, spell), Zone::Graveyard);
    assert_eq!(pool_total(&state, P0), 0, "{{1}}{{B}} plus {{B}}");
}

#[test]
fn feed_the_cycle_forages_by_exiling_three_cards_from_its_casters_graveyard() {
    let mut state = swamps();
    let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    let cards: Vec<ObjectId> = ["Lightning Bolt", "Llanowar Elves", "Swamp", "Island"]
        .into_iter()
        .map(|name| put(&mut state, P0, name, Zone::Graveyard))
        .collect();
    // An opponent's graveyard doesn't count.
    let theirs = put(&mut state, P1, "Wild Mongrel", Zone::Graveyard);
    let spell = feed(&mut state, false);
    assert_eq!(feed_modes(&state, spell), None, "only the exile is payable");
    cast(&mut state, spell, &[Target::Object(specter)]);
    let chosen = [cards[0], cards[2], cards[3]];
    for (index, card) in chosen.iter().enumerate() {
        match next(&mut state) {
            Decision::ChooseCostTargets {
                player,
                source,
                cost_kind,
                remaining,
                candidates,
            } => {
                assert_eq!((player, source), (P0, spell));
                assert_eq!(cost_kind, CostKind::ExileFromGraveyard);
                assert_eq!(usize::from(remaining), 3 - index);
                assert!(!candidates.contains(&theirs));
                assert!(candidates.contains(card), "{card:?} not in {candidates:?}");
                act(&mut state, Action::ChooseCostTarget(*card));
            }
            // The last pick is automatic once one candidate is left.
            Decision::CastSpellOrPass { .. } => break,
            other => panic!("expected the graveyard exile, got {other:?}"),
        }
    }
    settled(&mut state);
    for card in chosen {
        assert_eq!(zone(&state, card), Zone::Exile);
    }
    assert_eq!(zone(&state, cards[1]), Zone::Graveyard);
    assert_eq!(zone(&state, theirs), Zone::Graveyard);
    assert_eq!(zone(&state, specter), Zone::Graveyard);
    assert_eq!(pool_total(&state, P0), 0);

    // Two cards are not enough.
    let mut state = swamps();
    put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    put(&mut state, P0, "Lightning Bolt", Zone::Graveyard);
    put(&mut state, P0, "Swamp", Zone::Graveyard);
    put(&mut state, P1, "Island", Zone::Graveyard);
    let spell = feed(&mut state, false);
    assert!(!castable(&mut state, spell));
}

#[test]
fn feed_the_cycle_forages_by_sacrificing_a_food() {
    let mut state = swamps();
    let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    let food = put(&mut state, P0, "Food Token", Zone::Battlefield);
    let spell = feed(&mut state, false);
    assert_eq!(feed_modes(&state, spell), None, "only the Food is payable");
    cast(&mut state, spell, &[Target::Object(specter)]);
    settled(&mut state);
    assert!(!state.players[0].battlefield.contains(&food));
    assert_ne!(zone(&state, food), Zone::Battlefield);
    assert_eq!(zone(&state, specter), Zone::Graveyard);
    assert_eq!(pool_total(&state, P0), 0);

    // Another artifact, or an opponent's Food, is not a Food to sacrifice.
    let mut state = swamps();
    put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    put(&mut state, P0, "Clue Token", Zone::Battlefield);
    put(&mut state, P1, "Food Token", Zone::Battlefield);
    let spell = feed(&mut state, false);
    assert!(!castable(&mut state, spell));
}

#[test]
fn feed_the_cycle_offers_each_payable_cost_as_a_mode() {
    for mode in [0_u8, 1, 2] {
        let mut state = swamps();
        let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
        let food = put(&mut state, P0, "Food Token", Zone::Battlefield);
        let cards: Vec<ObjectId> = ["Lightning Bolt", "Swamp", "Island"]
            .into_iter()
            .map(|name| put(&mut state, P0, name, Zone::Graveyard))
            .collect();
        let spell = feed(&mut state, true);
        // Printed order: exile three, sacrifice a Food, pay {B}.
        assert_eq!(feed_modes(&state, spell), Some(vec![0, 1, 2]));
        assert!(castable(&mut state, spell));
        act(&mut state, Action::CastSpell(spell));
        match next(&mut state) {
            Decision::ChooseSpellMode { .. } => act(&mut state, Action::ChooseSpellMode(mode)),
            other => panic!("expected the cost choice, got {other:?}"),
        }
        choose_target(&mut state, Target::Object(specter));
        loop {
            match next(&mut state) {
                Decision::ChooseCostTargets {
                    cost_kind,
                    candidates,
                    ..
                } => {
                    assert_eq!(mode, 0, "only the exile asks");
                    assert_eq!(cost_kind, CostKind::ExileFromGraveyard);
                    act(&mut state, Action::ChooseCostTarget(candidates[0]));
                }
                Decision::CastSpellOrPass { .. } => break,
                other => panic!("unexpected cast decision {other:?}"),
            }
        }
        settled(&mut state);
        assert_eq!(zone(&state, specter), Zone::Graveyard, "mode {mode}");
        let exiled = cards
            .iter()
            .filter(|&&card| zone(&state, card) == Zone::Exile)
            .count();
        assert_eq!(exiled, if mode == 0 { 3 } else { 0 }, "mode {mode}");
        assert_eq!(
            state.players[0].battlefield.contains(&food),
            mode != 1,
            "mode {mode}"
        );
        // Only "pay {B}" spends the second {B}.
        assert_eq!(
            mana(&state, P0, ManaColor::B),
            u8::from(mode != 2),
            "mode {mode}"
        );
    }
}

#[test]
fn feed_the_cycle_destroys_target_creature_or_planeswalker() {
    let mut state = swamps();
    let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    let mongrel = put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    let karn = put(&mut state, P1, "Karn, the Great Creator", Zone::Hand);
    move_to(&mut state, karn, Zone::Battlefield);
    let swamp = put(&mut state, P1, "Swamp", Zone::Battlefield);
    let spell = feed(&mut state, true);
    let targets = cast_targets(&state, spell);
    for legal in [specter, mongrel, karn] {
        assert!(targets.contains(&Target::Object(legal)), "{targets:?}");
    }
    assert!(!targets.contains(&Target::Object(swamp)));
    assert!(!targets.contains(&Target::Player(P1)));
    cast(&mut state, spell, &[Target::Object(karn)]);
    settled(&mut state);
    assert_eq!(zone(&state, karn), Zone::Graveyard);
    assert_eq!(zone(&state, specter), Zone::Battlefield);
}

#[test]
fn feed_the_cycle_does_nothing_if_its_target_is_gone_but_its_cost_stays_paid() {
    let mut state = swamps();
    let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    let food = put(&mut state, P0, "Food Token", Zone::Battlefield);
    let spell = feed(&mut state, false);
    cast(&mut state, spell, &[Target::Object(specter)]);
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    // The creature leaves and returns: a new object the spell can't destroy.
    move_to(&mut state, specter, Zone::Hand);
    move_to(&mut state, specter, Zone::Battlefield);
    settled(&mut state);
    assert_eq!(zone(&state, specter), Zone::Battlefield);
    assert!(!state.players[0].battlefield.contains(&food));
    assert_eq!(zone(&state, spell), Zone::Graveyard);
}

// ---------------------------------------------------------------------------
// Nowhere to Run
// ---------------------------------------------------------------------------

const NTR: &str = "Nowhere to Run";

fn strength(state: &GameState, object: ObjectId) -> (i32, i32) {
    (
        engine::effective_power(state, object),
        engine::effective_toughness(state, object),
    )
}

#[test]
fn nowhere_to_run_has_flash_and_shrinks_target_creature_an_opponent_controls() {
    let mut state = swamps();
    let angler = put(&mut state, P1, "Gurmag Angler", Zone::Battlefield);
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let mongrel = put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    // Cast at instant speed, with a spell on the stack.
    let first = bolt(&mut state, P0);
    cast(&mut state, first, &[Target::Player(P1)]);
    let enchantment = put(&mut state, P0, NTR, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::B], 1);
    assert!(!state.stack.is_empty());
    cast(&mut state, enchantment, &[]);
    // Nowhere to Run resolves first; its trigger targets only an opponent's
    // creature.
    match settle(&mut state) {
        Some(Decision::ChooseTargets {
            player,
            legal_targets,
            ..
        }) => {
            assert_eq!(player, P0);
            assert!(legal_targets.contains(&Target::Object(angler)));
            assert!(legal_targets.contains(&Target::Object(elves)));
            assert!(!legal_targets.contains(&Target::Object(mongrel)));
            act(&mut state, Action::ChooseTarget(Target::Object(angler)));
        }
        other => panic!("expected the entry trigger's target, got {other:?}"),
    }
    settled(&mut state);
    assert_eq!(zone(&state, enchantment), Zone::Battlefield);
    assert_eq!(strength(&state, angler), (2, 2));
    assert_eq!(strength(&state, elves), (1, 1));
    assert_eq!(strength(&state, mongrel), (2, 2));
    assert_eq!(state.players[1].life, 17, "the Bolt resolved too");
    // Until end of turn.
    to_next_turn(&mut state);
    assert_eq!(strength(&state, angler), (5, 5));

    // A creature with toughness 3 or less dies.
    let mut state = swamps();
    let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    let enchantment = put(&mut state, P0, NTR, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::B], 1);
    cast(&mut state, enchantment, &[]);
    match settle(&mut state) {
        Some(Decision::ChooseTargets { .. }) => {
            act(&mut state, Action::ChooseTarget(Target::Object(specter)))
        }
        other => panic!("expected the entry trigger's target, got {other:?}"),
    }
    settled(&mut state);
    assert_eq!(zone(&state, specter), Zone::Graveyard);
}

#[test]
fn nowhere_to_run_entry_trigger_needs_an_opponents_creature() {
    let mut state = swamps();
    let mongrel = put(&mut state, P0, "Wild Mongrel", Zone::Battlefield);
    let enchantment = put(&mut state, P0, NTR, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::B], 1);
    cast(&mut state, enchantment, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, enchantment), Zone::Battlefield);
    assert_eq!(strength(&state, mongrel), (2, 2));
}

#[test]
fn nowhere_to_run_entry_trigger_does_nothing_if_its_target_leaves() {
    let mut state = swamps();
    let angler = put(&mut state, P1, "Gurmag Angler", Zone::Battlefield);
    let enchantment = put(&mut state, P0, NTR, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::B], 1);
    cast(&mut state, enchantment, &[]);
    match settle(&mut state) {
        Some(Decision::ChooseTargets { .. }) => {
            act(&mut state, Action::ChooseTarget(Target::Object(angler)))
        }
        other => panic!("expected the entry trigger's target, got {other:?}"),
    }
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    move_to(&mut state, angler, Zone::Hand);
    move_to(&mut state, angler, Zone::Battlefield);
    settled(&mut state);
    assert_eq!(strength(&state, angler), (5, 5));
}

#[test]
fn nowhere_to_run_lets_hexproof_creatures_of_opponents_be_targeted() {
    // Without Nowhere to Run, Slippery Bogle can't be targeted.
    let mut state = swamps();
    let bogle = put(&mut state, P1, "Slippery Bogle", Zone::Battlefield);
    let spell = bolt(&mut state, P0);
    assert!(!cast_targets(&state, spell).contains(&Target::Object(bogle)));

    // With it, any spell or ability of its controller can.
    put(&mut state, P0, NTR, Zone::Battlefield);
    assert!(cast_targets(&state, spell).contains(&Target::Object(bogle)));
    cast(&mut state, spell, &[Target::Object(bogle)]);
    settled(&mut state);
    assert_eq!(zone(&state, bogle), Zone::Graveyard);

    // Once it leaves, hexproof is back.
    let mut state = swamps();
    let bogle = put(&mut state, P1, "Slippery Bogle", Zone::Battlefield);
    let enchantment = put(&mut state, P0, NTR, Zone::Battlefield);
    let spell = bolt(&mut state, P0);
    assert!(cast_targets(&state, spell).contains(&Target::Object(bogle)));
    move_to(&mut state, enchantment, Zone::Graveyard);
    assert!(!cast_targets(&state, spell).contains(&Target::Object(bogle)));

    // An opponent's Nowhere to Run doesn't help against their own creatures.
    let mut state = swamps();
    let bogle = put(&mut state, P1, "Slippery Bogle", Zone::Battlefield);
    put(&mut state, P1, NTR, Zone::Battlefield);
    let spell = bolt(&mut state, P0);
    assert!(!cast_targets(&state, spell).contains(&Target::Object(bogle)));
}

#[test]
fn nowhere_to_run_entry_trigger_can_target_a_hexproof_creature() {
    let mut state = swamps();
    let bogle = put(&mut state, P1, "Slippery Bogle", Zone::Battlefield);
    let enchantment = put(&mut state, P0, NTR, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::B], 1);
    cast(&mut state, enchantment, &[]);
    match settle(&mut state) {
        Some(Decision::ChooseTargets { legal_targets, .. }) => {
            assert_eq!(legal_targets, vec![Target::Object(bogle)]);
            act(&mut state, Action::ChooseTarget(Target::Object(bogle)))
        }
        other => panic!("expected the entry trigger's target, got {other:?}"),
    }
    settled(&mut state);
    assert_eq!(zone(&state, bogle), Zone::Graveyard);
}

#[test]
fn nowhere_to_run_also_ignores_hexproof_from_a_color() {
    let mut state = swamps();
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    // Hexproof from red (Skrelv's grant).
    state.objects.get_mut(elves).v4.skrelv_grants_v1 = Some(vec![SkrelvGrantV1 {
        color: ManaColor::R,
        timestamp: 1,
    }]);
    let spell = bolt(&mut state, P0);
    assert!(!cast_targets(&state, spell).contains(&Target::Object(elves)));
    put(&mut state, P0, NTR, Zone::Battlefield);
    assert!(cast_targets(&state, spell).contains(&Target::Object(elves)));
    cast(&mut state, spell, &[Target::Object(elves)]);
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Graveyard);
}

#[test]
fn nowhere_to_run_stops_ward_of_opponents_creatures_only() {
    // Without it, targeting Tolarian Terror triggers ward.
    let mut state = swamps();
    let terror = put(&mut state, P1, "Tolarian Terror", Zone::Battlefield);
    let spell = bolt(&mut state, P0);
    cast(&mut state, spell, &[Target::Object(terror)]);
    priority(&mut state);
    assert_eq!(state.stack.len(), 2, "the Bolt and the ward trigger");
    assert!(state.stack.iter().any(|item| item.source == terror));

    // With it, ward doesn't trigger and the Bolt resolves.
    let mut state = swamps();
    let terror = put(&mut state, P1, "Tolarian Terror", Zone::Battlefield);
    put(&mut state, P0, NTR, Zone::Battlefield);
    let spell = bolt(&mut state, P0);
    cast(&mut state, spell, &[Target::Object(terror)]);
    priority(&mut state);
    assert_eq!(state.stack.len(), 1, "no ward trigger");
    assert!(state.engine.pending_triggers.is_empty());
    settled(&mut state);
    assert_eq!(zone(&state, spell), Zone::Graveyard);
    assert_eq!(state.objects.get(terror).damage, 3);

    // The Unagi's waterbend ward is a ward ability too.
    let mut state = swamps();
    let unagi = put(
        &mut state,
        P1,
        "The Unagi of Kyoshi Island",
        Zone::Battlefield,
    );
    put(&mut state, P0, NTR, Zone::Battlefield);
    let spell = bolt(&mut state, P0);
    cast(&mut state, spell, &[Target::Object(unagi)]);
    priority(&mut state);
    assert_eq!(state.stack.len(), 1, "no waterbend ward trigger");
    settled(&mut state);
    assert_eq!(state.objects.get(unagi).damage, 3);

    // The controller's own creatures keep ward against the opponent.
    let mut state = swamps();
    state.active_player = P1;
    state.priority_player = P1;
    let terror = put(&mut state, P0, "Tolarian Terror", Zone::Battlefield);
    put(&mut state, P0, NTR, Zone::Battlefield);
    let spell = bolt(&mut state, P1);
    match next(&mut state) {
        Decision::CastSpellOrPass {
            player,
            castable_spells,
            ..
        } => {
            assert_eq!(player, P1);
            assert!(castable_spells.contains(&spell));
        }
        other => panic!("expected P1's priority, got {other:?}"),
    }
    act(&mut state, Action::CastSpell(spell));
    choose_target(&mut state, Target::Object(terror));
    let _ = next(&mut state);
    assert_eq!(state.stack.len(), 2, "the Bolt and the ward trigger");
    assert!(state.stack.iter().any(|item| item.source == terror));
}

// ---------------------------------------------------------------------------
// Georgiou, Terran Emperor
// ---------------------------------------------------------------------------

const GEORGIOU: &str = "Georgiou, Terran Emperor";

/// Runs to P0's end step and resolves Georgiou's trigger.
fn georgiou_end_step(state: &mut GameState) {
    run_until(state, |s| {
        s.step == Step::End && s.active_player == P0 && !s.stack.is_empty()
    });
    assert_eq!(state.stack.len(), 1);
    settled(state);
}

fn officers(state: &GameState, player: PlayerId) -> Vec<ObjectId> {
    named(state, player, "Officer Token")
}

#[test]
fn georgiou_end_step_loses_three_and_draws_without_officers_above_zero() {
    let mut state = swamps();
    put(&mut state, P0, GEORGIOU, Zone::Battlefield);
    let hand = state.players[0].hand.len();
    georgiou_end_step(&mut state);
    assert_eq!(state.players[0].life, 17);
    assert_eq!(state.players[0].hand.len(), hand + 1);
    assert!(officers(&state, P0).is_empty());
    assert_eq!(state.players[1].life, 20);
}

#[test]
fn georgiou_end_step_creates_ten_officers_at_zero_life_or_less() {
    for life in [3, 1] {
        let mut state = swamps();
        put(&mut state, P0, GEORGIOU, Zone::Battlefield);
        state.players[0].life = life;
        georgiou_end_step(&mut state);
        assert_eq!(state.players[0].life, life - 3);
        let tokens = officers(&state, P0);
        assert_eq!(tokens.len(), 10, "life {life}");
        for token in tokens {
            assert_eq!(strength(&state, token), (1, 1));
            assert_eq!(state.objects.get(token).controller, P0);
        }
        assert!(officers(&state, P1).is_empty());
        // Georgiou's controller doesn't lose for having 0 or less life.
        assert!(!state.players[0].has_lost, "life {life}");
        to_next_turn(&mut state);
        assert!(!state.players[0].has_lost);
        assert_eq!(state.players[0].life, life - 3);
    }
}

#[test]
fn georgiou_checks_life_only_after_the_loss_and_draw() {
    // At 4 life the trigger leaves 1: no Officers.
    let mut state = swamps();
    put(&mut state, P0, GEORGIOU, Zone::Battlefield);
    state.players[0].life = 4;
    georgiou_end_step(&mut state);
    assert_eq!(state.players[0].life, 1);
    assert!(officers(&state, P0).is_empty());
    // At 0 before the trigger (but kept in the game by Georgiou) it still
    // makes Officers.
    let mut state = swamps();
    put(&mut state, P0, GEORGIOU, Zone::Battlefield);
    state.players[0].life = 0;
    georgiou_end_step(&mut state);
    assert_eq!(state.players[0].life, -3);
    assert_eq!(officers(&state, P0).len(), 10);
    assert!(!state.players[0].has_lost);
}

#[test]
fn georgiou_controller_loses_at_zero_life_once_it_leaves() {
    let mut state = swamps();
    let georgiou = put(&mut state, P0, GEORGIOU, Zone::Battlefield);
    state.players[0].life = 3;
    let spell = bolt(&mut state, P0);
    cast(&mut state, spell, &[Target::Player(P0)]);
    settled(&mut state);
    assert_eq!(state.players[0].life, 0);
    assert!(!state.players[0].has_lost);
    move_to(&mut state, georgiou, Zone::Graveyard);
    let decision = next(&mut state);
    assert!(state.players[0].has_lost, "{decision:?}");
    assert!(!state.players[1].has_lost);
}

#[test]
fn georgiou_keeps_its_controller_in_through_a_legend_rule_choice() {
    let mut state = swamps();
    let first = put(&mut state, P0, GEORGIOU, Zone::Battlefield);
    let second = put(&mut state, P0, GEORGIOU, Zone::Hand);
    state.players[0].life = 0;
    priority(&mut state);
    assert!(!state.players[0].has_lost);
    move_to(&mut state, second, Zone::Battlefield);
    match next(&mut state) {
        Decision::ChooseLegendPermanent { .. } => {}
        other => panic!("expected the legend rule, got {other:?}"),
    }
    assert!(!state.players[0].has_lost);
    act(&mut state, Action::ChooseLegendPermanent(second));
    settled(&mut state);
    assert_eq!(zone(&state, first), Zone::Graveyard);
    assert_eq!(zone(&state, second), Zone::Battlefield);
    assert!(!state.players[0].has_lost);
}

#[test]
fn georgiou_protects_only_its_controller_and_only_from_life_loss() {
    // An opponent's Georgiou doesn't keep P0 in the game.
    let mut state = swamps();
    put(&mut state, P1, GEORGIOU, Zone::Battlefield);
    state.players[0].life = 3;
    let spell = bolt(&mut state, P0);
    cast(&mut state, spell, &[Target::Player(P0)]);
    let _ = settle(&mut state);
    assert!(state.players[0].has_lost);

    // Drawing from an empty library still loses: the trigger's draw.
    let mut state = game(&[]);
    put(&mut state, P0, GEORGIOU, Zone::Battlefield);
    run_until(&mut state, |s| {
        s.step == Step::End && s.active_player == P0 && !s.stack.is_empty()
    });
    let _ = settle(&mut state);
    assert_eq!(state.players[0].life, 17);
    assert!(state.players[0].has_lost);
}

#[test]
fn georgiou_triggers_only_at_its_controllers_end_step() {
    let mut state = swamps();
    put(&mut state, P1, GEORGIOU, Zone::Battlefield);
    run_until(&mut state, |s| s.step == Step::End && s.active_player == P0);
    assert!(state.stack.is_empty());
    assert!(state.engine.pending_triggers.is_empty());
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P1);
    assert_eq!(state.players[0].life, 20);
    assert_eq!(state.players[1].life, 20);
    // On its controller's own end step it does trigger.
    run_until(&mut state, |s| {
        s.step == Step::End && s.active_player == P1 && !s.stack.is_empty()
    });
    settled(&mut state);
    assert_eq!(state.players[1].life, 17);
    assert_eq!(state.players[0].life, 20);
}

// ---------------------------------------------------------------------------
// Feed the Cycle escaped through Underworld Breach: the escape exile and the
// chosen additional cost are both paid (601.2h, in an order the caster picks).
// ---------------------------------------------------------------------------

/// Feed the Cycle in P0's graveyard under P0's Underworld Breach, with
/// `others` other cards in that graveyard and {1}{B} (plus `extra_black`
/// more {B}) floating.
fn breach_feed(
    others: usize,
    extra_black: bool,
) -> (GameState, ObjectId, ObjectId, Vec<ObjectId>) {
    let mut state = swamps();
    let specter = put(&mut state, P1, "Hypnotic Specter", Zone::Battlefield);
    put(&mut state, P0, "Underworld Breach", Zone::Battlefield);
    let spell = put(&mut state, P0, FEED, Zone::Graveyard);
    let fuel = ["Island", "Swamp", "Plains", "Forest", "Mountain", "Island"]
        .into_iter()
        .take(others)
        .map(|name| put(&mut state, P0, name, Zone::Graveyard))
        .collect();
    let colored: &[ManaColor] = if extra_black {
        &[ManaColor::B, ManaColor::B]
    } else {
        &[ManaColor::B]
    };
    pool(&mut state, P0, colored, 1);
    (state, spell, specter, fuel)
}

/// Casts `spell` from the graveyard, choosing `mode` if asked, `specter` as
/// the target, `order` for the payment order if asked, and the first
/// candidate of each cost pick. Returns the cost kinds picked, in order.
fn breach_cast(
    state: &mut GameState,
    spell: ObjectId,
    specter: ObjectId,
    mode: u8,
    order: u16,
) -> Vec<CostKind> {
    assert!(castable(state, spell));
    act(state, Action::CastSpell(spell));
    let mut kinds = Vec::new();
    loop {
        match next(state) {
            Decision::ChooseSpellMode { legal_modes, .. } => {
                assert!(legal_modes.contains(&mode), "{legal_modes:?}");
                act(state, Action::ChooseSpellMode(mode));
            }
            Decision::ChooseTargets { .. } => {
                act(state, Action::ChooseTarget(Target::Object(specter)))
            }
            Decision::ChooseEffectOption {
                source,
                option_count,
                ..
            } => {
                assert_eq!((source, option_count), (spell, 2), "the payment order");
                act(state, Action::ChooseEffectOption(order));
            }
            Decision::ChooseCostTargets {
                cost_kind,
                candidates,
                ..
            } => {
                kinds.push(cost_kind);
                act(state, Action::ChooseCostTarget(candidates[0]));
            }
            Decision::CastSpellOrPass { .. } => break,
            other => panic!("unexpected cast decision {other:?}"),
        }
    }
    assert_eq!(zone(state, spell), Zone::Stack, "the escaped spell is cast");
    assert_eq!(pool_total(state, P0), 0, "{{1}}{{B}}, plus {{B}} in mode 2");
    kinds
}

fn exiled(state: &GameState, cards: &[ObjectId]) -> usize {
    cards
        .iter()
        .filter(|&&card| zone(state, card) == Zone::Exile)
        .count()
}

#[test]
fn feed_the_cycle_escaped_through_breach_forages_by_exiling_three_more_cards() {
    // Escape exiles three other cards and the forage three more: five are
    // not enough, and the cast is not offered.
    let (mut state, spell, _, _) = breach_feed(5, false);
    assert!(!castable(&mut state, spell));
    for order in [0, 1] {
        let (mut state, spell, specter, fuel) = breach_feed(6, false);
        let kinds = breach_cast(&mut state, spell, specter, 0, order);
        assert_eq!(kinds, [CostKind::ExileFromGraveyard; 6], "order {order}");
        assert_eq!(exiled(&state, &fuel), 6, "order {order}");
        assert_eq!(state.stack.last().unwrap().v4.paid_cost_refs.len(), 6);
        settled(&mut state);
        assert_eq!(zone(&state, specter), Zone::Graveyard, "order {order}");
        assert_eq!(zone(&state, spell), Zone::Graveyard, "order {order}");
    }
}

#[test]
fn feed_the_cycle_escaped_through_breach_forages_by_sacrificing_a_food() {
    for order in [0, 1] {
        let (mut state, spell, specter, fuel) = breach_feed(3, false);
        let food = put(&mut state, P0, "Food Token", Zone::Battlefield);
        let kinds = breach_cast(&mut state, spell, specter, 1, order);
        // The lone Food may be picked without a prompt.
        let exiles = kinds
            .iter()
            .filter(|&&kind| kind == CostKind::ExileFromGraveyard)
            .count();
        assert_eq!(exiles, 3, "{kinds:?}");
        assert!(kinds.len() <= 4, "{kinds:?}");
        assert!(!state.players[0].battlefield.contains(&food), "order {order}");
        assert_eq!(exiled(&state, &fuel), 3, "order {order}");
        settled(&mut state);
        assert_eq!(zone(&state, specter), Zone::Graveyard, "order {order}");
        assert_eq!(zone(&state, spell), Zone::Graveyard, "order {order}");
    }
}

#[test]
fn feed_the_cycle_escaped_through_breach_can_pay_b() {
    let (mut state, spell, specter, fuel) = breach_feed(3, true);
    let kinds = breach_cast(&mut state, spell, specter, 2, 0);
    // Only the escape exile asks; its last pick, with one candidate left,
    // is automatic.
    assert_eq!(kinds, [CostKind::ExileFromGraveyard; 2]);
    assert_eq!(pool_total(&state, P0), 0, "{{1}}{{B}} plus {{B}}");
    settled(&mut state);
    assert_eq!(exiled(&state, &fuel), 3);
    assert_eq!(zone(&state, specter), Zone::Graveyard);
}
