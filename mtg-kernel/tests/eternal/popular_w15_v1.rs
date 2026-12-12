//! Rules tests for the December 2026 Standard top-10 lane w15:
//! Dimir Control and 4c Control.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::{card_id_by_name, CardCapability, Keywords, CARD_DEFS};
use mtg_kernel::engine::{self, Action, Decision};
use mtg_kernel::event::{self, ProposedEvent};
use mtg_kernel::ids::{ObjectId, PlayerId};
use mtg_kernel::mana::ManaColor;
use mtg_kernel::popular_w15_v1::exiled_with_pit;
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
