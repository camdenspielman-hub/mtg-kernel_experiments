//! Rules tests for the December 2026 Standard top-10 lane w14:
//! Jund Sacrifice.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::{
    card_id_by_name, CardCapability, CardType, Keywords, Subtype, Supertype, CARD_DEFS,
};
use mtg_kernel::engine::{self, Action, Decision, OptionalCostChoice};
use mtg_kernel::event::{self, ProposedEvent};
use mtg_kernel::ids::{ObjectId, PlayerId};
use mtg_kernel::mana::ManaColor;
use mtg_kernel::state::{GameObject, GameState, ObjectStateV4, Step, Target, Zone};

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

const FREEBOOTER: &str = "Greedy Freebooter";
const ZEALOT: &str = "Umbral Collar Zealot";
const SMAUG: &str = "Smaug the Magnificent";
const CHARM: &str = "Witherbloom Charm";
const VEHICLE: &str = "Vehicle Token";
const TREASURE: &str = "Treasure Token";
const BIOTECH: &str = "Biotech Specialist";
const SACKVILLE: &str = "The Sackville-Bagginses";
const PURSUIT: &str = "Obsessive Pursuit";
const LANDER: &str = "Lander Token";
const CLUE: &str = "Clue Token";
const ELVES: &str = "Llanowar Elves";

const P0: PlayerId = PlayerId::P0;
const P1: PlayerId = PlayerId::P1;

#[test]
fn w14_cards_are_registered() {
    for name in CARDS {
        assert!(card_id_by_name(name).is_some(), "{name}");
    }
}

// ---- Harness ------------------------------------------------------------------

fn id(name: &str) -> u16 {
    card_id_by_name(name).unwrap_or_else(|| panic!("{name}"))
}

fn game(library: &[&str]) -> GameState {
    let ids: Vec<u16> = library.iter().map(|name| id(name)).collect();
    let mut state = GameState::new_from_libraries(
        &ids,
        &ids,
        |id| CARD_DEFS[id as usize].object_name.into(),
        0x5046_0000_0000 + 0x1401,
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

fn pool(state: &mut GameState, player: PlayerId, colored: &[ManaColor], colorless: u8) {
    let pool = &mut state.players[player.index()].mana_pool;
    for color in colored {
        pool[color.pool_index()] += 1;
    }
    pool[ManaColor::C.pool_index()] += colorless;
}

fn zone(state: &GameState, object: ObjectId) -> Zone {
    state.objects.get(object).zone
}

/// Battlefield permanents `player` controls with this definition name.
fn named(state: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    let card_def = id(name);
    [P0, P1]
        .into_iter()
        .flat_map(|seat| state.players[seat.index()].battlefield.iter().copied())
        .filter(|&object| {
            let live = state.objects.get(object);
            live.zone == Zone::Battlefield && live.controller == player && live.card_def == card_def
        })
        .collect()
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

/// Passes priority and orders triggers until the stack and pending triggers
/// are empty, returning the first other decision if one interrupts.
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

fn activatable(state: &mut GameState, source: ObjectId, index: u8) -> bool {
    priority(state).1.contains(&(source, index))
}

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
        Decision::ChooseOptionalCost { .. } => {
            Action::ChooseOptionalCost(OptionalCostChoice::Decline)
        }
        Decision::Discard { count, choices, .. } => {
            Action::Discard(choices.into_iter().take(count as usize).collect())
        }
        other => panic!("unexpected choice: {other:?}"),
    }
}

fn run_until(
    state: &mut GameState,
    stop: impl Fn(&GameState) -> bool,
    mut answer: impl FnMut(&GameState, &Decision) -> Option<Action>,
) {
    for _ in 0..2000 {
        let decision = next(state);
        if stop(state) {
            return;
        }
        if let Some(action) = answer(state, &decision) {
            act(state, action);
            continue;
        }
        let action = match decision {
            Decision::CastSpellOrPass { .. } => Action::Pass,
            Decision::DeclareAttackers { .. } => Action::DeclareAttackers(Vec::new()),
            Decision::DeclareBlockers { .. } => Action::DeclareBlockers(Vec::new()),
            Decision::OrderTriggers { pending, .. } => {
                Action::OrderTriggers((0..pending.len()).collect())
            }
            Decision::ChooseCombatDamageRange { .. } => {
                Action::ChooseCombatDamageRange { upper_half: true }
            }
            Decision::ChooseAttackTarget {
                player, candidates, ..
            } => Action::ChooseAttackTarget(
                if candidates.contains(&Target::Player(player.opponent())) {
                    Target::Player(player.opponent())
                } else {
                    candidates[0]
                },
            ),
            other => first_answer(other),
        };
        act(state, action);
    }
    panic!("did not reach target state");
}

fn pass_until(state: &mut GameState, stop: impl Fn(&GameState) -> bool) {
    run_until(state, stop, |_, _| None);
}

/// Plays on to the next turn's first main phase.
fn to_next_turn(state: &mut GameState) {
    let turn = state.turn;
    let active = state.active_player;
    pass_until(state, |s| {
        (s.turn != turn || s.active_player != active) && s.step == Step::Main1
    });
}

fn cast(state: &mut GameState, spell: ObjectId) {
    assert!(priority(state).0.contains(&spell));
    act(state, Action::CastSpell(spell));
}

/// Casts Witherbloom Charm choosing `mode`, then its target if any.
fn cast_charm(state: &mut GameState, mode: u8, target: Option<Target>) -> ObjectId {
    let charm = put(state, P0, CHARM, Zone::Hand);
    pool(state, P0, &[ManaColor::B, ManaColor::G], 0);
    cast(state, charm);
    let Decision::ChooseSpellMode { legal_modes, .. } = next(state) else {
        panic!("Witherbloom Charm chooses one mode");
    };
    assert!(legal_modes.contains(&mode), "{mode} not in {legal_modes:?}");
    act(state, Action::ChooseSpellMode(mode));
    if let Some(target) = target {
        choose_target(state, target);
    }
    charm
}

fn choose_target(state: &mut GameState, target: Target) {
    let Decision::ChooseTargets { legal_targets, .. } = next(state) else {
        panic!("target decision")
    };
    assert!(
        legal_targets.contains(&target),
        "{target:?} in {legal_targets:?}"
    );
    act(state, Action::ChooseTarget(target));
}

/// Answers a pending scry 1 of P0's top card. Returns that card.
fn scry_one(state: &mut GameState, bottom: bool) -> ObjectId {
    let Some(Decision::ChooseEffectTargets {
        player: P0,
        max_targets: 1,
        legal_targets,
        ..
    }) = settle(state)
    else {
        panic!("scry 1");
    };
    let top = state.players[0].library[0];
    assert_eq!(legal_targets, vec![Target::Object(top)]);
    if bottom {
        act(state, Action::ChooseEffectTarget(Target::Object(top)));
        if let Decision::ChooseEffectTargets {
            can_finish: true, ..
        } = next(state)
        {
            act(state, Action::FinishEffectSelection);
        }
    } else {
        act(state, Action::FinishEffectSelection);
    }
    top
}

/// Answers a pending surveil 1 of P0's top card. Returns that card.
fn surveil_one(state: &mut GameState, graveyard: bool) -> ObjectId {
    let Some(Decision::ChooseEffectOption {
        player: P0,
        option_count: 2,
        ..
    }) = settle(state)
    else {
        panic!("surveil 1");
    };
    let top = state.players[0].library[0];
    act(state, Action::ChooseEffectOption(u16::from(graveyard)));
    top
}

/// Activates Umbral Collar Zealot sacrificing `sacrificed`. With a single
/// candidate the cost is paid without a prompt. Returns the candidates
/// offered, if a prompt was shown.
fn zealot_sacrifice(
    state: &mut GameState,
    zealot: ObjectId,
    sacrificed: ObjectId,
) -> Option<Vec<ObjectId>> {
    assert!(activatable(state, zealot, 0));
    act(state, Action::ActivateAbility(zealot, 0));
    let offered = match next(state) {
        Decision::ChooseCostTargets { candidates, .. } => {
            assert!(candidates.contains(&sacrificed), "{candidates:?}");
            assert!(!candidates.contains(&zealot), "another");
            act(state, Action::ChooseCostTarget(sacrificed));
            Some(candidates)
        }
        Decision::CastSpellOrPass { .. } => None,
        other => panic!("sacrifice cost, got {other:?}"),
    };
    // The driver pays the cost on the next advance.
    priority(state);
    assert_ne!(
        zone(state, sacrificed),
        Zone::Battlefield,
        "paid on activation"
    );
    assert!(state.stack.iter().any(|item| item.source == zealot));
    offered
}

fn power_toughness(state: &GameState, object: ObjectId) -> (i32, i32) {
    (
        engine::effective_power(state, object),
        engine::effective_toughness(state, object),
    )
}

// ---- Definitions --------------------------------------------------------------

#[test]
fn w14_batch_one_cards_are_full_with_their_printed_characteristics() {
    for name in [FREEBOOTER, ZEALOT, SMAUG, CHARM, VEHICLE] {
        let def = &CARD_DEFS[usize::from(id(name))];
        assert_eq!(def.capability, CardCapability::Full, "{name}");
        assert!(def.is_executable(), "{name}");
        assert!(def.has_full_support(), "{name}");
    }
    let mut state = plains();
    let smaug = put(&mut state, P0, SMAUG, Zone::Battlefield);
    assert!(engine::has_effective_keyword(
        &state,
        smaug,
        Keywords::FLYING
    ));
    assert!(engine::has_effective_keyword(
        &state,
        smaug,
        Keywords::HASTE
    ));
    let vehicle = &CARD_DEFS[usize::from(id(VEHICLE))];
    assert!(vehicle.is_token);
    assert_eq!(vehicle.types, &[CardType::Artifact]);
    assert_eq!(vehicle.subtypes, &[Subtype::Vehicle]);
    assert_eq!((vehicle.power, vehicle.toughness), (Some(3), Some(2)));
    let token = put(&mut state, P0, VEHICLE, Zone::Battlefield);
    assert_eq!(engine::object_color_mask(&state, token), 0, "colorless");
}

// ---- Greedy Freebooter -----------------------------------------------------------

#[test]
fn greedy_freebooter_dies_then_scries_one_and_creates_a_treasure() {
    for bottom in [false, true] {
        let mut state = plains();
        let freebooter = put(&mut state, P0, FREEBOOTER, Zone::Battlefield);
        let bolt = put(&mut state, P1, "Lightning Bolt", Zone::Hand);
        state.priority_player = P1;
        pool(&mut state, P1, &[ManaColor::R], 0);
        cast(&mut state, bolt);
        choose_target(&mut state, Target::Object(freebooter));
        let top = scry_one(&mut state, bottom);
        settled(&mut state);
        assert_eq!(zone(&state, freebooter), Zone::Graveyard);
        // The Treasure is the dying creature's controller's, not the killer's.
        assert_eq!(named(&state, P0, TREASURE).len(), 1);
        assert!(named(&state, P1, TREASURE).is_empty());
        let library = &state.players[0].library;
        assert_eq!(library.len(), 20);
        if bottom {
            assert_eq!(library.last(), Some(&top));
        } else {
            assert_eq!(library.first(), Some(&top));
        }
    }
}

#[test]
fn greedy_freebooter_leaving_for_another_zone_does_not_trigger() {
    let mut state = plains();
    let freebooter = put(&mut state, P0, FREEBOOTER, Zone::Battlefield);
    event::propose_and_commit(
        &mut state,
        ProposedEvent::zone_change(freebooter, Zone::Exile),
    );
    settled(&mut state);
    assert_eq!(zone(&state, freebooter), Zone::Exile);
    assert!(named(&state, P0, TREASURE).is_empty());
}

// ---- Umbral Collar Zealot -------------------------------------------------------

#[test]
fn umbral_collar_zealot_sacrifices_another_creature_or_artifact_to_surveil_one() {
    let mut state = plains();
    let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
    let land = put(&mut state, P0, "Forest", Zone::Battlefield);
    put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    assert!(
        !activatable(&mut state, zealot, 0),
        "not itself, a land, or an opponent's creature"
    );
    let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    for (sacrificed, graveyard) in [(treasure, true), (elves, false)] {
        let offered = zealot_sacrifice(&mut state, zealot, sacrificed);
        if sacrificed == treasure {
            let offered = offered.expect("a prompt between two candidates");
            assert_eq!(offered.len(), 2);
            assert!(offered.contains(&elves) && !offered.contains(&land));
        } else {
            assert_eq!(offered, None, "the last candidate is paid without a prompt");
        }
        let top = surveil_one(&mut state, graveyard);
        settled(&mut state);
        assert_ne!(zone(&state, sacrificed), Zone::Battlefield);
        assert_eq!(
            zone(&state, top),
            if graveyard {
                Zone::Graveyard
            } else {
                Zone::Library
            }
        );
        assert_eq!(state.players[0].library.first() == Some(&top), !graveyard);
    }
    assert_eq!(zone(&state, elves), Zone::Graveyard);
    assert_eq!(zone(&state, zealot), Zone::Battlefield);
    assert!(!state.objects.get(zealot).tapped, "no tap in the cost");
    assert!(
        !activatable(&mut state, zealot, 0),
        "nothing left to sacrifice"
    );
}

#[test]
fn umbral_collar_zealot_sacrificing_greedy_freebooter_triggers_its_death() {
    let mut state = plains();
    let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
    let freebooter = put(&mut state, P0, FREEBOOTER, Zone::Battlefield);
    zealot_sacrifice(&mut state, zealot, freebooter);
    // The death trigger goes on the stack above the surveil ability.
    scry_one(&mut state, true);
    surveil_one(&mut state, true);
    settled(&mut state);
    assert_eq!(zone(&state, freebooter), Zone::Graveyard);
    assert_eq!(named(&state, P0, TREASURE).len(), 1);
    assert_eq!(state.players[0].graveyard.len(), 2);
}

// ---- Smaug the Magnificent ---------------------------------------------------------

#[test]
fn smaug_attacks_with_haste_and_counts_treasures_as_the_trigger_resolves() {
    let mut state = plains();
    let smaug = put(&mut state, P0, SMAUG, Zone::Battlefield);
    state.objects.get_mut(smaug).summoning_sick = true;
    let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
    let first = put(&mut state, P0, TREASURE, Zone::Battlefield);
    let second = put(&mut state, P0, TREASURE, Zone::Battlefield);
    pass_until(&mut state, |s| s.step == Step::DeclareAttackers);
    let Decision::DeclareAttackers { eligible, .. } = next(&mut state) else {
        panic!("attack declaration");
    };
    assert!(eligible.contains(&smaug), "haste");
    act(&mut state, Action::DeclareAttackers(vec![smaug]));
    let Decision::ChooseTargets { legal_targets, .. } = next(&mut state) else {
        panic!("Smaug's any target");
    };
    for target in [
        Target::Player(P0),
        Target::Player(P1),
        Target::Object(smaug),
        Target::Object(zealot),
    ] {
        assert!(legal_targets.contains(&target), "{target:?}");
    }
    assert!(!legal_targets.contains(&Target::Object(first)));
    act(&mut state, Action::ChooseTarget(Target::Player(P1)));
    // In response, one of the two Treasures is sacrificed.
    assert!(activatable(&mut state, zealot, 0));
    act(&mut state, Action::ActivateAbility(zealot, 0));
    let Decision::ChooseCostTargets { candidates, .. } = next(&mut state) else {
        panic!("sacrifice cost");
    };
    assert!(candidates.contains(&second) && candidates.contains(&smaug));
    act(&mut state, Action::ChooseCostTarget(first));
    surveil_one(&mut state, false);
    settled(&mut state);
    assert_eq!(state.players[1].life, 19, "one Treasure left");
    pass_until(&mut state, |s| s.step == Step::Main2);
    assert_eq!(state.players[1].life, 15);
}

#[test]
fn smaug_attack_trigger_hits_a_creature_or_deals_nothing_without_treasures() {
    for treasures in [0usize, 1] {
        let mut state = plains();
        let smaug = put(&mut state, P0, SMAUG, Zone::Battlefield);
        let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
        for _ in 0..treasures {
            put(&mut state, P0, TREASURE, Zone::Battlefield);
        }
        let target = if treasures == 0 {
            Target::Player(P1)
        } else {
            Target::Object(elves)
        };
        pass_until(&mut state, |s| s.step == Step::DeclareAttackers);
        act(&mut state, Action::DeclareAttackers(vec![smaug]));
        choose_target(&mut state, target);
        pass_until(&mut state, |s| s.step == Step::Main2);
        assert_eq!(state.players[1].life, 16, "{treasures}");
        assert_eq!(
            zone(&state, elves),
            if treasures == 0 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(state.players[0].life, 20);
    }
}

#[test]
fn smaug_creates_a_treasure_at_the_beginning_of_its_controllers_upkeep_only() {
    let mut state = plains();
    put(&mut state, P0, SMAUG, Zone::Battlefield);
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P1);
    assert!(named(&state, P0, TREASURE).is_empty());
    assert!(named(&state, P1, TREASURE).is_empty());
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P0);
    assert_eq!(named(&state, P0, TREASURE).len(), 1);
    assert!(named(&state, P1, TREASURE).is_empty());
}

#[test]
fn smaug_counts_only_the_treasures_its_controller_controls() {
    let mut state = plains();
    let smaug = put(&mut state, P0, SMAUG, Zone::Battlefield);
    put(&mut state, P0, TREASURE, Zone::Battlefield);
    for _ in 0..2 {
        put(&mut state, P1, TREASURE, Zone::Battlefield);
    }
    pass_until(&mut state, |s| s.step == Step::DeclareAttackers);
    act(&mut state, Action::DeclareAttackers(vec![smaug]));
    choose_target(&mut state, Target::Player(P1));
    settled(&mut state);
    assert_eq!(life(&state, P1), 19, "one Treasure, not three");
    assert_eq!(named(&state, P1, TREASURE).len(), 2);
    pass_until(&mut state, |s| s.step == Step::Main2);
    assert_eq!(life(&state, P1), 15);
}

// ---- Witherbloom Charm -------------------------------------------------------------

#[test]
fn witherbloom_charm_may_sacrifice_a_permanent_you_control_to_draw_two() {
    for accept in [true, false] {
        let mut state = plains();
        let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
        let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
        put(&mut state, P1, "Swamp", Zone::Battlefield);
        let charm = cast_charm(&mut state, 0, None);
        let Some(Decision::ChooseEffectTargets {
            player: P0,
            legal_targets,
            can_finish: true,
            max_targets: 1,
            ..
        }) = settle(&mut state)
        else {
            panic!("optional sacrifice");
        };
        assert_eq!(
            legal_targets,
            vec![Target::Object(forest), Target::Object(treasure)]
        );
        act(
            &mut state,
            if accept {
                Action::ChooseEffectTarget(Target::Object(forest))
            } else {
                Action::FinishEffectSelection
            },
        );
        settled(&mut state);
        assert_eq!(zone(&state, charm), Zone::Graveyard);
        assert_eq!(
            zone(&state, forest),
            if accept {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(zone(&state, treasure), Zone::Battlefield);
        let drawn = if accept { 2 } else { 0 };
        assert_eq!(state.players[0].hand.len(), drawn);
        assert_eq!(state.players[0].library.len(), 20 - drawn);
        assert_eq!(state.players[0].life, 20);
    }
}

#[test]
fn witherbloom_charm_with_nothing_to_sacrifice_draws_nothing() {
    let mut state = plains();
    put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let charm = cast_charm(&mut state, 0, None);
    settled(&mut state);
    assert_eq!(zone(&state, charm), Zone::Graveyard);
    assert!(state.players[0].hand.is_empty());
    assert_eq!(state.players[0].library.len(), 20);
}

#[test]
fn witherbloom_charm_sacrificing_greedy_freebooter_draws_two_then_its_death_resolves() {
    let mut state = plains();
    let freebooter = put(&mut state, P0, FREEBOOTER, Zone::Battlefield);
    cast_charm(&mut state, 0, None);
    let Some(Decision::ChooseEffectTargets { legal_targets, .. }) = settle(&mut state) else {
        panic!("optional sacrifice");
    };
    assert_eq!(legal_targets, vec![Target::Object(freebooter)]);
    act(
        &mut state,
        Action::ChooseEffectTarget(Target::Object(freebooter)),
    );
    scry_one(&mut state, false);
    settled(&mut state);
    assert_eq!(state.players[0].hand.len(), 2);
    assert_eq!(zone(&state, freebooter), Zone::Graveyard);
    assert_eq!(named(&state, P0, TREASURE).len(), 1);
}

#[test]
fn witherbloom_charm_gains_five_life() {
    let mut state = plains();
    put(&mut state, P0, "Forest", Zone::Battlefield);
    let charm = cast_charm(&mut state, 1, None);
    settled(&mut state);
    assert_eq!(zone(&state, charm), Zone::Graveyard);
    assert_eq!(state.players[0].life, 25);
    assert!(state.players[0].hand.is_empty());
    assert_eq!(
        zone(&state, state.players[0].battlefield[0]),
        Zone::Battlefield
    );
}

#[test]
fn witherbloom_charm_destroys_a_nonland_permanent_with_mana_value_two_or_less() {
    let mut state = plains();
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let angler = put(&mut state, P1, "Gurmag Angler", Zone::Battlefield);
    let forest = put(&mut state, P1, "Forest", Zone::Battlefield);
    let treasure = put(&mut state, P1, TREASURE, Zone::Battlefield);
    let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
    let smaug = put(&mut state, P0, SMAUG, Zone::Battlefield);
    let charm = put(&mut state, P0, CHARM, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::B, ManaColor::G], 0);
    cast(&mut state, charm);
    let Decision::ChooseSpellMode { legal_modes, .. } = next(&mut state) else {
        panic!("mode");
    };
    assert_eq!(legal_modes, vec![0, 1, 2]);
    act(&mut state, Action::ChooseSpellMode(2));
    let Decision::ChooseTargets { legal_targets, .. } = next(&mut state) else {
        panic!("target");
    };
    for object in [elves, treasure, zealot] {
        assert!(
            legal_targets.contains(&Target::Object(object)),
            "{object:?}"
        );
    }
    for object in [angler, forest, smaug] {
        assert!(
            !legal_targets.contains(&Target::Object(object)),
            "{object:?}"
        );
    }
    assert!(!legal_targets.iter().any(|t| matches!(t, Target::Player(_))));
    act(&mut state, Action::ChooseTarget(Target::Object(elves)));
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Graveyard);
    assert_eq!(zone(&state, charm), Zone::Graveyard);
    for object in [angler, forest, treasure, zealot, smaug] {
        assert_eq!(zone(&state, object), Zone::Battlefield);
    }
}

#[test]
fn witherbloom_charm_destroy_mode_does_nothing_once_its_target_is_gone() {
    let mut state = plains();
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let other = put(&mut state, P1, "Wall of Roots", Zone::Battlefield);
    let charm = cast_charm(&mut state, 2, Some(Target::Object(elves)));
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    event::propose_and_commit(&mut state, ProposedEvent::zone_change(elves, Zone::Hand));
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Hand);
    assert_eq!(zone(&state, other), Zone::Battlefield);
    assert_eq!(zone(&state, charm), Zone::Graveyard);
    assert_eq!(state.players[0].life, 20);
    assert!(state.players[0].hand.is_empty());
}

// ---- Vehicle Token -----------------------------------------------------------------

#[test]
fn vehicle_token_crews_for_one_into_a_three_two_artifact_creature() {
    let mut state = plains();
    let vehicle = put(&mut state, P0, VEHICLE, Zone::Battlefield);
    assert!(!engine::object_has_type(
        &state,
        vehicle,
        CardType::Creature
    ));
    assert!(!activatable(&mut state, vehicle, 0), "nobody to crew");
    let wall = put(&mut state, P0, "Wall of Roots", Zone::Battlefield);
    assert!(
        !activatable(&mut state, vehicle, 0),
        "power 0 is not enough"
    );
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    state.objects.get_mut(elves).summoning_sick = true;
    assert!(
        activatable(&mut state, vehicle, 0),
        "a summoning-sick creature crews"
    );
    act(&mut state, Action::ActivateAbility(vehicle, 0));
    match next(&mut state) {
        Decision::ChooseEffectTargets { legal_targets, .. } => {
            assert!(legal_targets.contains(&Target::Object(elves)));
            act(
                &mut state,
                Action::ChooseEffectTarget(Target::Object(elves)),
            );
        }
        other => panic!("expected a crew choice, got {other:?}"),
    }
    if let Decision::ChooseEffectTargets {
        can_finish: true, ..
    } = next(&mut state)
    {
        act(&mut state, Action::FinishEffectSelection);
    }
    settled(&mut state);
    assert!(state.objects.get(elves).tapped);
    assert!(!state.objects.get(wall).tapped);
    assert!(engine::object_has_type(&state, vehicle, CardType::Creature));
    assert!(engine::object_has_type(&state, vehicle, CardType::Artifact));
    assert!(engine::has_effective_subtype(
        &state,
        vehicle,
        Subtype::Vehicle
    ));
    assert_eq!(power_toughness(&state, vehicle), (3, 2));
    to_next_turn(&mut state);
    assert!(!engine::object_has_type(
        &state,
        vehicle,
        CardType::Creature
    ));
}

// ---- Batch two: shared helpers ------------------------------------------------------

/// Passes priority until the stack and pending triggers are empty, answering
/// every trigger target with the opponent of its chooser (or the first legal
/// target) and ordering simultaneous triggers as offered. Panics on any
/// other choice.
fn settle_targeting_opponent(state: &mut GameState) {
    for _ in 0..200 {
        match settle(state) {
            None => return,
            Some(Decision::ChooseTargets {
                player,
                legal_targets,
                ..
            }) => {
                let opponent = Target::Player(player.opponent());
                let target = if legal_targets.contains(&opponent) {
                    opponent
                } else {
                    legal_targets[0]
                };
                act(state, Action::ChooseTarget(target));
            }
            Some(other) => panic!("unexpected choice: {other:?}"),
        }
    }
    panic!("did not settle");
}

/// Activates Umbral Collar Zealot sacrificing `sacrificed`, answering the
/// cost prompt if there is one, and stops before any trigger is announced.
fn activate_zealot(state: &mut GameState, zealot: ObjectId, sacrificed: ObjectId) {
    assert!(activatable(state, zealot, 0));
    act(state, Action::ActivateAbility(zealot, 0));
    if let Decision::ChooseCostTargets { candidates, .. } = next(state) {
        assert!(candidates.contains(&sacrificed), "{candidates:?}");
        act(state, Action::ChooseCostTarget(sacrificed));
    }
}

/// Resolves everything, keeping every surveilled card on top and every
/// trigger aimed at the opponent.
fn settle_keeping_surveils(state: &mut GameState) {
    for _ in 0..200 {
        match settle(state) {
            None => return,
            Some(Decision::ChooseEffectOption {
                option_count: 2, ..
            }) => act(state, Action::ChooseEffectOption(0)),
            Some(Decision::ChooseTargets {
                player,
                legal_targets,
                ..
            }) => {
                let opponent = Target::Player(player.opponent());
                assert!(legal_targets.contains(&opponent), "{legal_targets:?}");
                act(state, Action::ChooseTarget(opponent));
            }
            Some(other) => panic!("unexpected choice: {other:?}"),
        }
    }
    panic!("did not settle");
}

/// Sacrifices `object` the way an effect does, outside any ability.
fn sacrifice_directly(state: &mut GameState, object: ObjectId) {
    event::log_sacrifice(state, object);
    event::propose_and_commit(state, ProposedEvent::zone_change(object, Zone::Graveyard));
}

fn life(state: &GameState, player: PlayerId) -> i32 {
    state.players[player.index()].life
}

// ---- Batch two: definitions ----------------------------------------------------------

#[test]
fn w14_batch_two_cards_are_full_with_their_printed_characteristics() {
    for name in [BIOTECH, SACKVILLE, PURSUIT, LANDER] {
        let def = &CARD_DEFS[usize::from(id(name))];
        assert_eq!(def.capability, CardCapability::Full, "{name}");
        assert!(def.is_executable(), "{name}");
        assert!(def.has_full_support(), "{name}");
    }
    let biotech = &CARD_DEFS[usize::from(id(BIOTECH))];
    assert_eq!(biotech.types, &[CardType::Creature]);
    assert_eq!(biotech.subtypes, &[Subtype::Insect, Subtype::Scientist]);
    assert_eq!((biotech.power, biotech.toughness), (Some(1), Some(3)));
    let sackville = &CARD_DEFS[usize::from(id(SACKVILLE))];
    assert_eq!(sackville.supertypes, &[Supertype::Legendary]);
    assert_eq!(sackville.subtypes, &[Subtype::Halfling, Subtype::Citizen]);
    assert_eq!((sackville.power, sackville.toughness), (Some(2), Some(2)));
    let pursuit = &CARD_DEFS[usize::from(id(PURSUIT))];
    assert_eq!(pursuit.types, &[CardType::Enchantment]);
    let lander = &CARD_DEFS[usize::from(id(LANDER))];
    assert!(lander.is_token);
    assert_eq!(lander.types, &[CardType::Artifact]);
    assert_eq!(lander.subtypes, &[Subtype::Lander]);
    assert_eq!((lander.power, lander.toughness), (None, None));
}

// ---- Biotech Specialist and the Lander token -------------------------------------------

#[test]
fn biotech_specialist_enters_and_creates_a_lander_token() {
    let mut state = plains();
    let biotech = put(&mut state, P0, BIOTECH, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::R, ManaColor::G], 0);
    cast(&mut state, biotech);
    settled(&mut state);
    assert_eq!(zone(&state, biotech), Zone::Battlefield);
    let landers = named(&state, P0, LANDER);
    assert_eq!(landers.len(), 1);
    let lander = landers[0];
    assert!(state.objects.get(lander).v4.is_token);
    assert!(engine::object_has_type(&state, lander, CardType::Artifact));
    assert!(!engine::object_has_type(&state, lander, CardType::Creature));
    assert!(engine::has_effective_subtype(
        &state,
        lander,
        Subtype::Lander
    ));
    assert_eq!(engine::object_color_mask(&state, lander), 0, "colorless");
    assert!(named(&state, P1, LANDER).is_empty());
    assert_eq!(life(&state, P1), 20, "nothing was sacrificed");
}

#[test]
fn lander_token_pays_two_taps_and_sacrifices_itself_to_fetch_a_basic_land_tapped() {
    let mut state = plains();
    let passage = put(&mut state, P0, "Fabled Passage", Zone::Library);
    let elves = put(&mut state, P0, ELVES, Zone::Library);
    let forest = put(&mut state, P0, "Forest", Zone::Library);
    let lander = put(&mut state, P0, LANDER, Zone::Battlefield);
    // An artifact that is not a creature taps the turn it arrives.
    state.objects.get_mut(lander).summoning_sick = true;
    assert!(!activatable(&mut state, lander, 0), "{{2}} unpaid");
    pool(&mut state, P0, &[], 2);
    state.objects.get_mut(lander).tapped = true;
    assert!(!activatable(&mut state, lander, 0), "{{T}} in the cost");
    state.objects.get_mut(lander).tapped = false;
    assert!(activatable(&mut state, lander, 0));
    act(&mut state, Action::ActivateAbility(lander, 0));
    priority(&mut state);
    assert_ne!(
        zone(&state, lander),
        Zone::Battlefield,
        "sacrificed as a cost"
    );
    assert_eq!(
        state.players[0].mana_pool.iter().sum::<u8>(),
        0,
        "{{2}} paid"
    );
    let Some(Decision::ChooseEffectTargets {
        player: P0,
        legal_targets,
        ..
    }) = settle(&mut state)
    else {
        panic!("library search");
    };
    assert!(legal_targets.contains(&Target::Object(forest)));
    assert!(legal_targets.contains(&Target::Object(state.players[0].library[3])));
    assert!(
        !legal_targets.contains(&Target::Object(passage)),
        "not basic"
    );
    assert!(
        !legal_targets.contains(&Target::Object(elves)),
        "not a land"
    );
    act(
        &mut state,
        Action::ChooseEffectTarget(Target::Object(forest)),
    );
    if let Decision::ChooseEffectTargets {
        can_finish: true, ..
    } = next(&mut state)
    {
        act(&mut state, Action::FinishEffectSelection);
    }
    settled(&mut state);
    assert_eq!(zone(&state, forest), Zone::Battlefield);
    assert_eq!(state.objects.get(forest).controller, P0);
    assert!(state.objects.get(forest).tapped, "tapped");
    assert_eq!(state.players[0].library.len(), 22);
    assert!(named(&state, P0, LANDER).is_empty());
}

#[test]
fn biotech_specialist_deals_two_to_target_opponent_whenever_you_sacrifice_an_artifact() {
    let mut state = plains();
    let biotech = put(&mut state, P0, BIOTECH, Zone::Battlefield);
    let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
    let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    // A creature that is not an artifact: no trigger.
    activate_zealot(&mut state, zealot, elves);
    surveil_one(&mut state, false);
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Graveyard);
    assert_eq!(life(&state, P1), 20);
    // The Treasure: the trigger targets an opponent, never its controller.
    activate_zealot(&mut state, zealot, treasure);
    let Decision::ChooseTargets {
        player: P0,
        legal_targets,
        ..
    } = next(&mut state)
    else {
        panic!("Biotech Specialist's target");
    };
    assert_eq!(legal_targets, vec![Target::Player(P1)]);
    act(&mut state, Action::ChooseTarget(Target::Player(P1)));
    // It resolves above the surveil ability.
    priority(&mut state);
    assert_eq!(state.stack.last().map(|item| item.source), Some(biotech));
    surveil_one(&mut state, false);
    assert_eq!(life(&state, P1), 18);
    settled(&mut state);
    assert_eq!(life(&state, P1), 18);
    assert_eq!(life(&state, P0), 20);
}

#[test]
fn biotech_specialist_ignores_an_opponents_artifact_sacrifice() {
    let mut state = plains();
    put(&mut state, P0, BIOTECH, Zone::Battlefield);
    let zealot = put(&mut state, P1, ZEALOT, Zone::Battlefield);
    let treasure = put(&mut state, P1, TREASURE, Zone::Battlefield);
    state.priority_player = P1;
    activate_zealot(&mut state, zealot, treasure);
    let Some(Decision::ChooseEffectOption {
        player: P1,
        option_count: 2,
        ..
    }) = settle(&mut state)
    else {
        panic!("P1's surveil, and no Biotech trigger");
    };
    act(&mut state, Action::ChooseEffectOption(0));
    settled(&mut state);
    assert_eq!(zone(&state, treasure), Zone::Graveyard);
    assert_eq!((life(&state, P0), life(&state, P1)), (20, 20));
}

#[test]
fn biotech_specialist_and_sackville_see_a_lander_sacrificed_for_its_own_ability() {
    let mut state = plains();
    put(&mut state, P0, BIOTECH, Zone::Battlefield);
    put(&mut state, P0, SACKVILLE, Zone::Battlefield);
    let lander = put(&mut state, P0, LANDER, Zone::Battlefield);
    pool(&mut state, P0, &[], 2);
    assert!(activatable(&mut state, lander, 0));
    act(&mut state, Action::ActivateAbility(lander, 0));
    let mut searched = false;
    for _ in 0..50 {
        match settle(&mut state) {
            None => break,
            Some(Decision::ChooseTargets {
                player: P0,
                legal_targets,
                ..
            }) => {
                assert_eq!(legal_targets, vec![Target::Player(P1)]);
                act(&mut state, Action::ChooseTarget(Target::Player(P1)));
            }
            Some(Decision::ChooseEffectTargets {
                player: P0,
                legal_targets,
                selected_count: 0,
                ..
            }) => {
                // Both triggers resolve before the search below them.
                assert_eq!(life(&state, P1), 17);
                searched = true;
                act(&mut state, Action::ChooseEffectTarget(legal_targets[0]));
            }
            Some(Decision::ChooseEffectTargets {
                can_finish: true, ..
            }) => act(&mut state, Action::FinishEffectSelection),
            Some(other) => panic!("unexpected choice: {other:?}"),
        }
    }
    assert!(searched);
    assert_eq!(life(&state, P1), 17, "2 from Biotech, 1 from Sackville");
    let lands: Vec<ObjectId> = state.players[0]
        .battlefield
        .iter()
        .copied()
        .filter(|&object| engine::object_has_type(&state, object, CardType::Land))
        .collect();
    assert_eq!(lands.len(), 1);
    assert!(state.objects.get(lands[0]).tapped);
}

#[test]
fn a_treasure_sacrificed_for_mana_triggers_biotech_and_sackville() {
    let mut state = plains();
    put(&mut state, P0, BIOTECH, Zone::Battlefield);
    put(&mut state, P0, SACKVILLE, Zone::Battlefield);
    let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
    act(
        &mut state,
        Action::ActivateManaAbilityChoice(treasure, ManaColor::B),
    );
    assert_eq!(state.players[0].mana_pool[ManaColor::B.pool_index()], 1);
    assert_ne!(zone(&state, treasure), Zone::Battlefield);
    settle_targeting_opponent(&mut state);
    assert_eq!(life(&state, P1), 17);
    assert_eq!(life(&state, P0), 20);
}

#[test]
fn biotech_specialist_leaving_after_the_artifact_still_sees_it() {
    let mut state = plains();
    let biotech = put(&mut state, P0, BIOTECH, Zone::Battlefield);
    let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
    // One batch: the Treasure is sacrificed, then Biotech Specialist. A
    // sacrifice trigger looks back in time, so Biotech saw the Treasure go.
    sacrifice_directly(&mut state, treasure);
    sacrifice_directly(&mut state, biotech);
    let Decision::ChooseTargets {
        player: P0,
        legal_targets,
        ..
    } = next(&mut state)
    else {
        panic!("Biotech Specialist's look-back trigger");
    };
    assert_eq!(legal_targets, vec![Target::Player(P1)]);
    act(&mut state, Action::ChooseTarget(Target::Player(P1)));
    settled(&mut state);
    assert_eq!(zone(&state, biotech), Zone::Graveyard);
    assert_eq!(life(&state, P1), 18);
}

#[test]
fn biotech_specialist_arriving_after_the_sacrifice_does_not_trigger() {
    let mut state = plains();
    let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
    let biotech = put(&mut state, P0, BIOTECH, Zone::Hand);
    sacrifice_directly(&mut state, treasure);
    event::propose_and_commit(
        &mut state,
        ProposedEvent::zone_change(biotech, Zone::Battlefield),
    );
    // Only its entry trigger: the Lander token, and no damage prompt.
    settled(&mut state);
    assert_eq!(zone(&state, biotech), Zone::Battlefield);
    assert_eq!(named(&state, P0, LANDER).len(), 1);
    assert_eq!(life(&state, P1), 20);
}

// ---- The Sackville-Bagginses --------------------------------------------------------

#[test]
fn sackville_may_sacrifice_another_creature_or_artifact_to_draw_and_make_a_treasure() {
    for accept in [true, false] {
        let mut state = plains();
        let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
        let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
        let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
        let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
        let sackville = put(&mut state, P0, SACKVILLE, Zone::Hand);
        pool(&mut state, P0, &[ManaColor::B], 1);
        cast(&mut state, sackville);
        let Some(Decision::ChooseEffectTargets {
            player: P0,
            legal_targets,
            can_finish: true,
            max_targets: 1,
            ..
        }) = settle(&mut state)
        else {
            panic!("optional sacrifice");
        };
        // Not itself, a land, or an opponent's creature.
        assert_eq!(
            legal_targets,
            vec![Target::Object(elves), Target::Object(treasure)]
        );
        act(
            &mut state,
            if accept {
                Action::ChooseEffectTarget(Target::Object(elves))
            } else {
                Action::FinishEffectSelection
            },
        );
        settled(&mut state);
        assert_eq!(zone(&state, sackville), Zone::Battlefield);
        assert_eq!(
            zone(&state, elves),
            if accept {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        for object in [treasure, forest, theirs] {
            assert_eq!(zone(&state, object), Zone::Battlefield);
        }
        let drawn = usize::from(accept);
        assert_eq!(state.players[0].hand.len(), drawn);
        assert_eq!(state.players[0].library.len(), 20 - drawn);
        assert_eq!(named(&state, P0, TREASURE).len(), 1 + drawn);
        assert_eq!(life(&state, P1), 20, "the Elves are not a token");
    }
}

#[test]
fn sackville_sacrificing_a_token_on_entry_also_drains_one() {
    let mut state = plains();
    let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
    let sackville = put(&mut state, P0, SACKVILLE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::B], 1);
    cast(&mut state, sackville);
    let Some(Decision::ChooseEffectTargets { legal_targets, .. }) = settle(&mut state) else {
        panic!("optional sacrifice");
    };
    assert_eq!(legal_targets, vec![Target::Object(treasure)]);
    act(
        &mut state,
        Action::ChooseEffectTarget(Target::Object(treasure)),
    );
    let Some(Decision::ChooseTargets {
        player: P0,
        legal_targets,
        ..
    }) = settle(&mut state)
    else {
        panic!("the token trigger's target");
    };
    assert_eq!(legal_targets, vec![Target::Player(P1)]);
    // The draw and the new Treasure came first, with the entry ability.
    assert_eq!(state.players[0].hand.len(), 1);
    act(&mut state, Action::ChooseTarget(Target::Player(P1)));
    settled(&mut state);
    assert_eq!(life(&state, P1), 19);
    assert_eq!(life(&state, P0), 20);
    let treasures = named(&state, P0, TREASURE);
    assert_eq!(treasures.len(), 1);
    assert_ne!(treasures[0], treasure);
}

#[test]
fn sackville_with_nothing_else_to_sacrifice_does_nothing() {
    let mut state = plains();
    put(&mut state, P0, "Forest", Zone::Battlefield);
    put(&mut state, P1, TREASURE, Zone::Battlefield);
    let sackville = put(&mut state, P0, SACKVILLE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::B], 1);
    cast(&mut state, sackville);
    settled(&mut state);
    assert_eq!(zone(&state, sackville), Zone::Battlefield);
    assert!(state.players[0].hand.is_empty());
    assert!(named(&state, P0, TREASURE).is_empty());
}

#[test]
fn sackville_drains_one_whenever_you_sacrifice_a_token_but_not_a_nontoken() {
    let mut state = plains();
    let sackville = put(&mut state, P0, SACKVILLE, Zone::Battlefield);
    let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
    let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    activate_zealot(&mut state, zealot, elves);
    surveil_one(&mut state, false);
    settled(&mut state);
    assert_eq!(life(&state, P1), 20, "a nontoken creature");
    activate_zealot(&mut state, zealot, treasure);
    let Decision::ChooseTargets {
        player: P0,
        legal_targets,
        ..
    } = next(&mut state)
    else {
        panic!("Sackville's target");
    };
    assert_eq!(legal_targets, vec![Target::Player(P1)]);
    act(&mut state, Action::ChooseTarget(Target::Player(P1)));
    priority(&mut state);
    assert_eq!(state.stack.last().map(|item| item.source), Some(sackville));
    settle_keeping_surveils(&mut state);
    assert_eq!(life(&state, P1), 19);
    assert_eq!(life(&state, P0), 20);
}

#[test]
fn sackville_ignores_an_opponents_token_sacrifice() {
    let mut state = plains();
    put(&mut state, P0, SACKVILLE, Zone::Battlefield);
    let treasure = put(&mut state, P1, TREASURE, Zone::Battlefield);
    sacrifice_directly(&mut state, treasure);
    settled(&mut state);
    assert_ne!(zone(&state, treasure), Zone::Battlefield);
    assert_eq!((life(&state, P0), life(&state, P1)), (20, 20));
}

// ---- Obsessive Pursuit --------------------------------------------------------------

#[test]
fn obsessive_pursuit_enters_losing_one_life_and_making_a_clue() {
    let mut state = plains();
    let pursuit = put(&mut state, P0, PURSUIT, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::B], 1);
    cast(&mut state, pursuit);
    settled(&mut state);
    assert_eq!(zone(&state, pursuit), Zone::Battlefield);
    assert_eq!(life(&state, P0), 19);
    assert_eq!(named(&state, P0, CLUE).len(), 1);
    assert!(named(&state, P1, CLUE).is_empty());
    assert_eq!(life(&state, P1), 20);
}

#[test]
fn obsessive_pursuit_loses_one_and_makes_a_clue_at_its_controllers_upkeep_only() {
    let mut state = plains();
    put(&mut state, P0, PURSUIT, Zone::Battlefield);
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P1);
    assert_eq!(life(&state, P0), 20);
    assert!(named(&state, P0, CLUE).is_empty());
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P0);
    assert_eq!(life(&state, P0), 19);
    assert_eq!(named(&state, P0, CLUE).len(), 1);
    assert!(named(&state, P1, CLUE).is_empty());
}

/// Moves to declare attackers, attacks with `attackers`, and returns the
/// legal targets of Obsessive Pursuit's trigger.
fn attack_with(state: &mut GameState, attackers: Vec<ObjectId>) -> Vec<Target> {
    pass_until(state, |s| s.step == Step::DeclareAttackers);
    act(state, Action::DeclareAttackers(attackers));
    let Decision::ChooseTargets {
        player: P0,
        legal_targets,
        ..
    } = next(state)
    else {
        panic!("Obsessive Pursuit's target");
    };
    legal_targets
}

#[test]
fn obsessive_pursuit_puts_x_counters_where_x_is_permanents_you_sacrificed_this_turn() {
    for sacrificed in [0usize, 1, 2] {
        let mut state = plains();
        let pursuit = put(&mut state, P0, PURSUIT, Zone::Battlefield);
        let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
        let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
        let wall = put(&mut state, P0, "Wall of Roots", Zone::Battlefield);
        let blocker = put(&mut state, P1, "Gurmag Angler", Zone::Battlefield);
        for _ in 0..sacrificed {
            let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
            activate_zealot(&mut state, zealot, treasure);
            surveil_one(&mut state, false);
            settled(&mut state);
        }
        // The opponent's sacrifice is theirs, not yours.
        let theirs = put(&mut state, P1, TREASURE, Zone::Battlefield);
        sacrifice_directly(&mut state, theirs);
        settled(&mut state);
        let legal = attack_with(&mut state, vec![elves, zealot]);
        assert!(legal.contains(&Target::Object(elves)));
        assert!(legal.contains(&Target::Object(zealot)));
        for object in [pursuit, wall, blocker] {
            assert!(!legal.contains(&Target::Object(object)), "{object:?}");
        }
        assert!(!legal.iter().any(|t| matches!(t, Target::Player(_))));
        act(&mut state, Action::ChooseTarget(Target::Object(elves)));
        settled(&mut state);
        assert_eq!(
            state.objects.get(elves).counters.plus1_plus1,
            sacrificed as i32
        );
        assert_eq!(state.objects.get(zealot).counters.plus1_plus1, 0);
        assert!(!engine::has_effective_keyword(
            &state,
            elves,
            Keywords::LIFELINK
        ));
        assert_eq!(
            power_toughness(&state, elves),
            (1 + sacrificed as i32, 1 + sacrificed as i32)
        );
    }
}

#[test]
fn obsessive_pursuit_counts_a_sacrifice_in_response_and_grants_lifelink_at_three() {
    let mut state = plains();
    put(&mut state, P0, PURSUIT, Zone::Battlefield);
    let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let treasures: Vec<ObjectId> = (0..3)
        .map(|_| put(&mut state, P0, TREASURE, Zone::Battlefield))
        .collect();
    for &treasure in &treasures[..2] {
        activate_zealot(&mut state, zealot, treasure);
        surveil_one(&mut state, false);
        settled(&mut state);
    }
    attack_with(&mut state, vec![elves]);
    act(&mut state, Action::ChooseTarget(Target::Object(elves)));
    // In response, the third permanent: X is counted as the ability resolves.
    activate_zealot(&mut state, zealot, treasures[2]);
    surveil_one(&mut state, false);
    settled(&mut state);
    assert_eq!(state.objects.get(elves).counters.plus1_plus1, 3);
    assert!(engine::has_effective_keyword(
        &state,
        elves,
        Keywords::LIFELINK
    ));
    pass_until(&mut state, |s| s.step == Step::Main2);
    assert_eq!(life(&state, P1), 16);
    assert_eq!(life(&state, P0), 24, "lifelink");
    to_next_turn(&mut state);
    assert!(
        !engine::has_effective_keyword(&state, elves, Keywords::LIFELINK),
        "until end of turn"
    );
    assert_eq!(state.objects.get(elves).counters.plus1_plus1, 3);
}

#[test]
fn obsessive_pursuit_forgets_last_turns_sacrifices() {
    let mut state = plains();
    put(&mut state, P0, PURSUIT, Zone::Battlefield);
    let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    for _ in 0..3 {
        let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
        activate_zealot(&mut state, zealot, treasure);
        surveil_one(&mut state, false);
        settled(&mut state);
    }
    to_next_turn(&mut state);
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P0);
    assert_eq!(life(&state, P0), 19, "one upkeep");
    attack_with(&mut state, vec![elves]);
    act(&mut state, Action::ChooseTarget(Target::Object(elves)));
    settled(&mut state);
    assert_eq!(state.objects.get(elves).counters.plus1_plus1, 0);
    assert!(!engine::has_effective_keyword(
        &state,
        elves,
        Keywords::LIFELINK
    ));
}

#[test]
fn obsessive_pursuit_does_nothing_once_its_target_is_gone() {
    let mut state = plains();
    put(&mut state, P0, PURSUIT, Zone::Battlefield);
    let zealot = put(&mut state, P0, ZEALOT, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
    activate_zealot(&mut state, zealot, treasure);
    surveil_one(&mut state, false);
    settled(&mut state);
    attack_with(&mut state, vec![elves, zealot]);
    act(&mut state, Action::ChooseTarget(Target::Object(elves)));
    // In response, the target itself is sacrificed.
    activate_zealot(&mut state, zealot, elves);
    surveil_one(&mut state, false);
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Graveyard);
    assert_eq!(state.objects.get(zealot).counters.plus1_plus1, 0);
    assert!(!engine::has_effective_keyword(
        &state,
        zealot,
        Keywords::LIFELINK
    ));
}

// ---- Batch three: Lively Dirge ------------------------------------------------------

const DIRGE: &str = "Lively Dirge";
/// Creature cards by mana value: 0, 2, 3, 4 and 7 (Llanowar Elves is 1).
const ARBOR: &str = "Dryad Arbor";
const MONGREL: &str = "Wild Mongrel";
const TIMBERWATCH: &str = "Timberwatch Elf";
const GUARDIAN: &str = "Guardian of the Guildpact";
const ANGLER: &str = "Gurmag Angler";
const BOLT: &str = "Lightning Bolt";

fn swamps() -> GameState {
    game(&["Swamp"; 20])
}

/// The Spree surcharge of each Lively Dirge mode set: search only, return
/// only, both.
const DIRGE_EXTRA: [u8; 3] = [1, 2, 3];

/// Casts Lively Dirge from P0's hand with exactly {1}{B} plus the mode
/// set's surcharge in the pool, choosing `mode` when more than one set is
/// affordable.
fn cast_dirge(state: &mut GameState, mode: u8) -> ObjectId {
    let dirge = put(state, P0, DIRGE, Zone::Hand);
    pool(
        state,
        P0,
        &[ManaColor::B],
        1 + DIRGE_EXTRA[usize::from(mode)],
    );
    cast(state, dirge);
    if let Decision::ChooseSpellMode { legal_modes, .. } = next(state) {
        assert!(legal_modes.contains(&mode), "{mode} not in {legal_modes:?}");
        act(state, Action::ChooseSpellMode(mode));
    }
    dirge
}

/// Answers Lively Dirge's search: a nonempty library must give up a card,
/// and any card can be chosen.
fn answer_dirge_search(state: &mut GameState, card: ObjectId) {
    let Some(Decision::ChooseEffectTargets {
        player: P0,
        min_targets: 1,
        max_targets: 1,
        can_finish: false,
        legal_targets,
        ..
    }) = settle(state)
    else {
        panic!("Lively Dirge's search");
    };
    assert_eq!(legal_targets.len(), state.players[0].library.len());
    assert!(legal_targets.contains(&Target::Object(card)));
    act(state, Action::ChooseEffectTarget(Target::Object(card)));
}

/// Answers one of Lively Dirge's "up to" return choices, which must offer
/// exactly `offered`: returns `pick`, or declines.
fn answer_dirge_return(state: &mut GameState, offered: &[ObjectId], pick: Option<ObjectId>) {
    let Some(Decision::ChooseEffectTargets {
        player: P0,
        min_targets: 0,
        max_targets: 1,
        can_finish: true,
        legal_targets,
        ..
    }) = settle(state)
    else {
        panic!("Lively Dirge's return choice");
    };
    assert_eq!(
        legal_targets,
        offered
            .iter()
            .map(|&card| Target::Object(card))
            .collect::<Vec<_>>()
    );
    act(
        state,
        match pick {
            Some(card) => Action::ChooseEffectTarget(Target::Object(card)),
            None => Action::FinishEffectSelection,
        },
    );
}

fn shuffles(state: &GameState) -> usize {
    state
        .observation_journal
        .notes()
        .iter()
        .filter(|note| {
            note.kind == mtg_kernel::state::ObservationNoteKindV1::LibraryRandomized { owner: P0 }
        })
        .count()
}

fn assert_returned(state: &GameState, cards: &[ObjectId]) {
    for &card in cards {
        let live = state.objects.get(card);
        assert_eq!(live.zone, Zone::Battlefield, "{}", live.name);
        assert_eq!(live.controller, P0, "{}", live.name);
    }
}

#[test]
fn w14_batch_three_lively_dirge_is_full_with_three_spree_mode_sets() {
    let def = &CARD_DEFS[usize::from(id(DIRGE))];
    assert_eq!(def.capability, CardCapability::Full);
    assert!(def.is_executable());
    assert!(def.has_full_support());
    assert_eq!(def.types, &[CardType::Sorcery]);
    assert_eq!(def.mana_value, 2);
    assert!(def.mode2.is_some() && def.mode3.is_some());
    assert!(def.additional_modes.is_empty());
    // {1}{B} alone pays for no mode set; each `+` cost adds to it.
    for (extra, legal) in [
        (0, None),
        (1, Some(vec![0])),
        (2, Some(vec![0, 1])),
        (3, Some(vec![0, 1, 2])),
    ] {
        let mut state = swamps();
        put(&mut state, P0, ELVES, Zone::Graveyard);
        let dirge = put(&mut state, P0, DIRGE, Zone::Hand);
        pool(&mut state, P0, &[ManaColor::B], 1 + extra);
        let castable = priority(&mut state).0.contains(&dirge);
        assert_eq!(castable, legal.is_some(), "extra {extra}");
        let Some(legal) = legal else { continue };
        act(&mut state, Action::CastSpell(dirge));
        match next(&mut state) {
            Decision::ChooseSpellMode { legal_modes, .. } => assert_eq!(legal_modes, legal),
            // A single affordable mode set is chosen without a decision.
            _ => assert_eq!(legal, vec![0]),
        }
    }
}

#[test]
fn lively_dirge_search_mode_puts_any_card_into_the_graveyard_then_shuffles() {
    let mut state = swamps();
    let bolt = put(&mut state, P0, BOLT, Zone::Library);
    put(&mut state, P0, GUARDIAN, Zone::Library);
    let elves = put(&mut state, P0, ELVES, Zone::Graveyard);
    let shuffled = shuffles(&state);
    let dirge = cast_dirge(&mut state, 0);
    answer_dirge_search(&mut state, bolt);
    // The search alone returns nothing.
    settled(&mut state);
    assert_eq!(state.players[0].mana_pool, [0; 6], "{{1}}{{B}} plus {{1}}");
    assert_eq!(zone(&state, bolt), Zone::Graveyard);
    assert_eq!(state.players[0].library.len(), 21);
    assert_eq!(shuffles(&state), shuffled + 1);
    assert_eq!(zone(&state, elves), Zone::Graveyard);
    assert_eq!(zone(&state, dirge), Zone::Graveyard);
}

#[test]
fn lively_dirge_return_mode_returns_two_creature_cards_with_total_mana_value_four_or_less() {
    let mut state = swamps();
    let elves = put(&mut state, P0, ELVES, Zone::Graveyard);
    let mongrel = put(&mut state, P0, MONGREL, Zone::Graveyard);
    let bolt = put(&mut state, P0, BOLT, Zone::Graveyard);
    let timberwatch = put(&mut state, P0, TIMBERWATCH, Zone::Graveyard);
    let angler = put(&mut state, P0, ANGLER, Zone::Graveyard);
    let guardian = put(&mut state, P0, GUARDIAN, Zone::Graveyard);
    let theirs = put(&mut state, P1, ELVES, Zone::Graveyard);
    let dirge = cast_dirge(&mut state, 1);
    // Only P0's creature cards, and none over 4: not the Angler, the Bolt or
    // the opponent's Elves.
    answer_dirge_return(
        &mut state,
        &[elves, mongrel, timberwatch, guardian],
        Some(timberwatch),
    );
    // 3 + 2 would be 5: only the Elves still fit.
    answer_dirge_return(&mut state, &[elves], Some(elves));
    settled(&mut state);
    assert_eq!(state.players[0].mana_pool, [0; 6], "{{1}}{{B}} plus {{2}}");
    assert_returned(&state, &[timberwatch, elves]);
    for card in [mongrel, bolt, angler, guardian] {
        assert_eq!(zone(&state, card), Zone::Graveyard);
    }
    assert_eq!(zone(&state, theirs), Zone::Graveyard);
    assert_eq!(state.players[0].library.len(), 20, "no search");
    assert_eq!(zone(&state, dirge), Zone::Graveyard);
}

#[test]
fn lively_dirge_second_card_must_fit_what_the_first_left_of_four() {
    // (first card, second offer, second pick) over a graveyard of mana
    // values 4, 2, 1 and 0.
    for case in 0..3 {
        let mut state = swamps();
        let guardian = put(&mut state, P0, GUARDIAN, Zone::Graveyard);
        let mongrel = put(&mut state, P0, MONGREL, Zone::Graveyard);
        let elves = put(&mut state, P0, ELVES, Zone::Graveyard);
        let arbor = put(&mut state, P0, ARBOR, Zone::Graveyard);
        let (first, offered, second) = match case {
            0 => (guardian, vec![arbor], arbor),
            1 => (mongrel, vec![elves, arbor], elves),
            _ => (arbor, vec![guardian, mongrel, elves], guardian),
        };
        cast_dirge(&mut state, 1);
        answer_dirge_return(&mut state, &[guardian, mongrel, elves, arbor], Some(first));
        answer_dirge_return(&mut state, &offered, Some(second));
        settled(&mut state);
        assert_returned(&state, &[first, second]);
        assert_eq!(
            state.players[0].graveyard.len(),
            3,
            "the other two and the Dirge"
        );
    }
}

#[test]
fn lively_dirge_returns_a_four_alone_without_a_second_offer() {
    let mut state = swamps();
    let guardian = put(&mut state, P0, GUARDIAN, Zone::Graveyard);
    let elves = put(&mut state, P0, ELVES, Zone::Graveyard);
    cast_dirge(&mut state, 1);
    answer_dirge_return(&mut state, &[guardian, elves], Some(guardian));
    // Nothing fits in what is left, so there is no second choice.
    settled(&mut state);
    assert_returned(&state, &[guardian]);
    assert_eq!(zone(&state, elves), Zone::Graveyard);
}

#[test]
fn lively_dirge_may_return_one_card_or_none() {
    for return_one in [false, true] {
        let mut state = swamps();
        let elves = put(&mut state, P0, ELVES, Zone::Graveyard);
        let mongrel = put(&mut state, P0, MONGREL, Zone::Graveyard);
        cast_dirge(&mut state, 1);
        if return_one {
            answer_dirge_return(&mut state, &[elves, mongrel], Some(elves));
            answer_dirge_return(&mut state, &[mongrel], None);
        } else {
            answer_dirge_return(&mut state, &[elves, mongrel], None);
        }
        settled(&mut state);
        assert_eq!(
            zone(&state, elves),
            if return_one {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(zone(&state, mongrel), Zone::Graveyard);
    }
}

#[test]
fn lively_dirge_return_mode_with_no_eligible_creature_card_does_nothing() {
    let mut state = swamps();
    let angler = put(&mut state, P0, ANGLER, Zone::Graveyard);
    let bolt = put(&mut state, P0, BOLT, Zone::Graveyard);
    put(&mut state, P1, ELVES, Zone::Graveyard);
    let dirge = cast_dirge(&mut state, 1);
    settled(&mut state);
    assert_eq!(zone(&state, angler), Zone::Graveyard);
    assert_eq!(zone(&state, bolt), Zone::Graveyard);
    assert_eq!(zone(&state, dirge), Zone::Graveyard);
    assert!(state.players[0].battlefield.is_empty());
    assert!(state.players[1].battlefield.is_empty());
}

#[test]
fn lively_dirge_with_both_modes_can_return_the_card_it_searched_for() {
    let mut state = swamps();
    let elves = put(&mut state, P0, ELVES, Zone::Graveyard);
    let timberwatch = put(&mut state, P0, TIMBERWATCH, Zone::Library);
    let shuffled = shuffles(&state);
    cast_dirge(&mut state, 2);
    // The search resolves first, then the return.
    answer_dirge_search(&mut state, timberwatch);
    answer_dirge_return(&mut state, &[elves, timberwatch], Some(timberwatch));
    answer_dirge_return(&mut state, &[elves], Some(elves));
    settled(&mut state);
    assert_eq!(state.players[0].mana_pool, [0; 6], "{{1}}{{B}} plus {{3}}");
    assert_returned(&state, &[timberwatch, elves]);
    assert_eq!(state.players[0].library.len(), 20);
    assert_eq!(shuffles(&state), shuffled + 1);
}

#[test]
fn lively_dirge_returned_creatures_enter_together_and_their_entry_triggers_fire() {
    let mut state = swamps();
    let biotech = put(&mut state, P0, BIOTECH, Zone::Graveyard);
    let guide = put(&mut state, P0, "Guide of Souls", Zone::Graveyard);
    cast_dirge(&mut state, 1);
    // Biotech Specialist is chosen first, Guide of Souls second.
    answer_dirge_return(&mut state, &[biotech, guide], Some(biotech));
    answer_dirge_return(&mut state, &[guide], Some(guide));
    settled(&mut state);
    assert_returned(&state, &[biotech, guide]);
    // They enter at once, so Guide of Souls sees Biotech Specialist enter
    // ("whenever another creature you control enters, you gain 1 life").
    assert_eq!(life(&state, P0), 21);
    // Biotech Specialist's "When this creature enters" trigger resolved.
    assert_eq!(named(&state, P0, LANDER).len(), 1);
}

// ---- Q, Stacking the Deck ---------------------------------------------------------

const Q: &str = "Q, Stacking the Deck";
/// The dedicated index of the ability Q grants an exiled card.
const Q_GRANTED: u8 = 252;

fn mana(state: &GameState, player: PlayerId, color: ManaColor) -> u8 {
    state.players[player.index()].mana_pool[color.pool_index()]
}

/// Casts Q from P0's hand with exactly {2}{R}{R} and resolves it and its
/// entry trigger.
fn cast_q(state: &mut GameState) -> ObjectId {
    let q = put(state, P0, Q, Zone::Hand);
    pool(state, P0, &[ManaColor::R, ManaColor::R], 2);
    cast(state, q);
    settled(state);
    assert_eq!(zone(state, q), Zone::Battlefield);
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    q
}

/// P0's library is 20 Plains and `nonland`; Q enters and exiles `nonland`,
/// which gains the ability. P0 holds a Plains to pay its cost.
fn q_grants(nonland: &str) -> (GameState, ObjectId, ObjectId, ObjectId) {
    let mut state = plains();
    let card = put(&mut state, P0, nonland, Zone::Library);
    let q = cast_q(&mut state);
    assert_eq!(zone(&state, card), Zone::Exile);
    let paid = put(&mut state, P0, "Plains", Zone::Hand);
    (state, q, card, paid)
}

/// Activates the ability `card` was granted, exiling `paid` from P0's hand:
/// chosen when the hand offers more than one card.
fn activate_granted(state: &mut GameState, card: ObjectId, paid: ObjectId) {
    assert!(activatable(state, card, Q_GRANTED));
    let hand = state.players[0].hand.clone();
    act(state, Action::ActivateAbility(card, Q_GRANTED));
    match next(state) {
        Decision::ChooseCostTargets {
            player: P0,
            cost_kind: engine::CostKind::ExileFromHandV1,
            remaining: 1,
            candidates,
            ..
        } => {
            // Any card in the hand can pay.
            assert_eq!(candidates, hand);
            act(state, Action::ChooseCostTarget(paid));
            assert!(matches!(
                next(state),
                Decision::CastSpellOrPass { player: P0, .. }
            ));
        }
        // A single card in hand is exiled without a choice.
        Decision::CastSpellOrPass { player: P0, .. } => assert_eq!(hand, vec![paid]),
        other => panic!("exile a card from your hand: {other:?}"),
    }
    assert_eq!(zone(state, paid), Zone::Exile);
    assert!(!state.players[0].hand.contains(&paid));
    assert_eq!(state.stack.len(), 1, "the ability is on the stack");
}

/// Resolves the granted ability to its offer to cast the copy, which is
/// the only candidate. Returns the copy.
fn copy_offer(state: &mut GameState, card: ObjectId) -> ObjectId {
    let Some(Decision::ChooseEffectTargets {
        player: P0,
        min_targets: 0,
        max_targets: 1,
        can_finish: true,
        legal_targets,
        ..
    }) = settle(state)
    else {
        panic!("Q's copy offer");
    };
    let [Target::Object(copy)] = legal_targets[..] else {
        panic!("one copy offered: {legal_targets:?}");
    };
    assert_ne!(copy, card);
    let live = state.objects.get(copy);
    assert_eq!(live.zone, Zone::Exile);
    assert!(state.exile.contains(&copy));
    assert_eq!(live.card_def, state.objects.get(card).card_def);
    assert_eq!((live.owner, live.controller), (P0, P0));
    assert!(!live.v4.is_token);
    copy
}

/// Whether `object` is listed in any zone or on the stack.
fn exists(state: &GameState, object: ObjectId) -> bool {
    state.exile.contains(&object)
        || state.stack.iter().any(|item| item.source == object)
        || [P0, P1].into_iter().any(|seat| {
            let zones = &state.players[seat.index()];
            zones.hand.contains(&object)
                || zones.library.contains(&object)
                || zones.graveyard.contains(&object)
                || zones.battlefield.contains(&object)
        })
}

/// The objects with `card`'s definition other than `card` itself: the
/// copies Q's ability created.
fn copies_of(state: &GameState, card: ObjectId) -> Vec<ObjectId> {
    let card_def = state.objects.get(card).card_def;
    state
        .objects
        .iter()
        .filter(|&(object, live)| object != card && live.card_def == card_def)
        .map(|(object, _)| object)
        .collect()
}

#[test]
fn w14_batch_four_q_is_full_with_its_printed_characteristics() {
    let def = &CARD_DEFS[usize::from(id(Q))];
    assert_eq!(def.capability, CardCapability::Full);
    assert!(def.is_executable());
    assert!(def.has_full_support());
    assert_eq!(def.types, &[CardType::Creature]);
    assert_eq!(def.subtypes, &[Subtype::Q]);
    assert_eq!(def.supertypes, &[Supertype::Legendary]);
    assert_eq!((def.power, def.toughness), (Some(4), Some(4)));
    assert_eq!(def.mana_value, 4);
    assert!(def.activated_abilities.is_empty(), "Q's ability is granted");
    let mut state = plains();
    let q = put(&mut state, P0, Q, Zone::Hand);
    // {2}{R}{R}: three red and one other is not enough.
    pool(&mut state, P0, &[ManaColor::R], 3);
    assert!(!priority(&mut state).0.contains(&q));
    pool(&mut state, P0, &[ManaColor::R], 0);
    assert!(priority(&mut state).0.contains(&q));
}

#[test]
fn q_enters_shuffles_then_exiles_cards_until_a_nonland_card_which_gains_the_ability() {
    let mut state = plains();
    let bolt = put(&mut state, P0, BOLT, Zone::Library);
    let shuffled = shuffles(&state);
    cast_q(&mut state);
    assert_eq!(shuffles(&state), shuffled + 1);
    assert_eq!(zone(&state, bolt), Zone::Exile);
    // Every other card exiled is a land from above Lightning Bolt; the rest
    // of the library stays.
    let exiled = state.exile.clone();
    assert_eq!(exiled.last(), Some(&bolt), "exiled one at a time");
    for &card in &exiled[..exiled.len() - 1] {
        assert_eq!(state.objects.get(card).name, "Plains");
    }
    assert_eq!(exiled.len() + state.players[0].library.len(), 21);
    assert!(!state.players[0].library.contains(&bolt));
    // Only Lightning Bolt gained the ability, and only while P0 has a card
    // in hand to pay for it.
    assert!(!activatable(&mut state, bolt, Q_GRANTED));
    put(&mut state, P0, "Plains", Zone::Hand);
    let (_, abilities) = priority(&mut state);
    assert_eq!(abilities, vec![(bolt, Q_GRANTED)]);
}

#[test]
fn q_with_no_nonland_card_in_the_library_exiles_it_all_and_grants_nothing() {
    let libraries: [&[&str]; 2] = [&["Plains"; 20], &[]];
    for library in libraries {
        let mut state = game(library);
        cast_q(&mut state);
        assert!(state.players[0].library.is_empty());
        assert_eq!(state.exile.len(), library.len());
        put(&mut state, P0, "Plains", Zone::Hand);
        let (_, abilities) = priority(&mut state);
        assert!(abilities.is_empty(), "{abilities:?}");
    }
}

#[test]
fn q_granted_ability_casts_a_copy_paying_its_cost_and_the_copy_then_ceases_to_exist() {
    let (mut state, _, bolt, paid) = q_grants(BOLT);
    // Another card in hand: the cost is chosen.
    let kept = put(&mut state, P0, ELVES, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::R], 0);
    activate_granted(&mut state, bolt, paid);
    let copy = copy_offer(&mut state, bolt);
    let saved = serde_json::to_vec(&state).unwrap();
    let mut restored: GameState = serde_json::from_slice(&saved).unwrap();
    let mut live = state;
    for branch in [&mut live, &mut restored] {
        act(branch, Action::ChooseEffectTarget(Target::Object(copy)));
        choose_target(branch, Target::Player(P1));
        settled(branch);
        // The copy was cast paying {R}.
        assert_eq!(mana(branch, P0, ManaColor::R), 0);
        assert_eq!(life(branch, P1), 17);
        // A copy of a card is never a card: it does not stay in the
        // graveyard (704.5e).
        assert!(!exists(branch, copy));
        assert!(!branch.players[0].graveyard.contains(&copy));
        assert_eq!(zone(branch, bolt), Zone::Exile);
        assert_eq!(branch.players[0].hand, vec![kept]);
    }
    assert_eq!(live.state_hash(), restored.state_hash());
    // The card keeps the ability: it can be activated again.
    let again = put(&mut live, P0, "Plains", Zone::Hand);
    pool(&mut live, P0, &[ManaColor::R], 0);
    activate_granted(&mut live, bolt, again);
    let second = copy_offer(&mut live, bolt);
    assert_ne!(second, copy);
}

#[test]
fn q_granted_ability_creature_copy_enters_as_a_token() {
    let (mut state, _, elves, paid) = q_grants(ELVES);
    pool(&mut state, P0, &[ManaColor::G], 0);
    activate_granted(&mut state, elves, paid);
    let copy = copy_offer(&mut state, elves);
    act(&mut state, Action::ChooseEffectTarget(Target::Object(copy)));
    settled(&mut state);
    assert_eq!(mana(&state, P0, ManaColor::G), 0);
    assert_eq!(named(&state, P0, ELVES), vec![copy]);
    assert!(state.objects.get(copy).v4.is_token, "608.3f");
    assert_eq!(zone(&state, elves), Zone::Exile);
    // As a token it ceases to exist once it leaves the battlefield.
    event::propose_and_commit(
        &mut state,
        ProposedEvent::zone_change(copy, Zone::Graveyard),
    );
    settled(&mut state);
    assert!(!exists(&state, copy));
    assert!(state.players[0].graveyard.is_empty());
}

#[test]
fn q_granted_ability_copy_not_cast_ceases_to_exist_and_the_cost_stays_paid() {
    let (mut state, _, bolt, paid) = q_grants(BOLT);
    pool(&mut state, P0, &[ManaColor::R], 0);
    activate_granted(&mut state, bolt, paid);
    let copy = copy_offer(&mut state, bolt);
    act(&mut state, Action::FinishEffectSelection);
    settled(&mut state);
    assert!(!exists(&state, copy));
    assert_eq!(mana(&state, P0, ManaColor::R), 1, "nothing was cast");
    assert_eq!(life(&state, P1), 20);
    assert_eq!(zone(&state, paid), Zone::Exile);
    assert_eq!(zone(&state, bolt), Zone::Exile);
}

#[test]
fn q_granted_ability_with_an_unaffordable_copy_offers_nothing_and_the_copy_ceases() {
    let (mut state, _, bolt, paid) = q_grants(BOLT);
    // No red mana: the copy cannot be cast.
    activate_granted(&mut state, bolt, paid);
    settled(&mut state);
    let copies = copies_of(&state, bolt);
    assert_eq!(copies.len(), 1);
    assert!(!exists(&state, copies[0]));
    assert_eq!(life(&state, P1), 20);
    assert_eq!(zone(&state, paid), Zone::Exile);
    assert!(state.players[0].hand.is_empty());
}

#[test]
fn q_granted_ability_needs_a_card_in_hand_and_works_only_during_its_owners_turn() {
    let (mut state, _, bolt, _) = q_grants(BOLT);
    // Q's entry may have exiled the whole library; P0 still has draws.
    for _ in 0..3 {
        put(&mut state, P0, "Plains", Zone::Library);
    }
    assert!(activatable(&mut state, bolt, Q_GRANTED));
    // On the opponent's turn P0 cannot activate it.
    run_until(
        &mut state,
        |s| s.active_player == P1 && s.priority_player == P0,
        |_, _| None,
    );
    let Decision::CastSpellOrPass {
        player: P0,
        activatable_abilities,
        ..
    } = next(&mut state)
    else {
        panic!("P0 has priority during P1's turn");
    };
    assert!(!activatable_abilities.contains(&(bolt, Q_GRANTED)));
    // Back on P0's turn it can be activated, at any time P0 has priority.
    run_until(
        &mut state,
        |s| s.active_player == P0 && s.step == Step::Upkeep && s.priority_player == P0,
        |_, _| None,
    );
    assert!(activatable(&mut state, bolt, Q_GRANTED));
    // Not without a card in hand.
    for card in state.players[0].hand.clone() {
        event::propose_and_commit(
            &mut state,
            ProposedEvent::zone_change(card, Zone::Graveyard),
        );
    }
    assert!(state.players[0].hand.is_empty());
    assert!(!activatable(&mut state, bolt, Q_GRANTED));
}

#[test]
fn q_granted_ability_stays_after_q_leaves_and_ends_when_the_card_leaves_exile() {
    let (mut state, q, bolt, _) = q_grants(BOLT);
    // The card gained the ability; Q leaving does not end it.
    event::propose_and_commit(&mut state, ProposedEvent::zone_change(q, Zone::Graveyard));
    settled(&mut state);
    assert!(activatable(&mut state, bolt, Q_GRANTED));
    // "Only if this card is exiled": a new object back in exile has no
    // ability.
    event::propose_and_commit(
        &mut state,
        ProposedEvent::zone_change(bolt, Zone::Graveyard),
    );
    settled(&mut state);
    assert!(!activatable(&mut state, bolt, Q_GRANTED));
    event::propose_and_commit(&mut state, ProposedEvent::zone_change(bolt, Zone::Exile));
    settled(&mut state);
    assert_eq!(zone(&state, bolt), Zone::Exile);
    assert!(!activatable(&mut state, bolt, Q_GRANTED));
}

#[test]
fn q_granted_ability_resolves_with_last_known_information_after_the_card_leaves() {
    let (mut state, _, bolt, paid) = q_grants(BOLT);
    pool(&mut state, P0, &[ManaColor::R], 0);
    activate_granted(&mut state, bolt, paid);
    // In response, the card leaves exile; the ability still copies it.
    event::propose_and_commit(
        &mut state,
        ProposedEvent::zone_change(bolt, Zone::Graveyard),
    );
    let copy = copy_offer(&mut state, bolt);
    act(&mut state, Action::ChooseEffectTarget(Target::Object(copy)));
    choose_target(&mut state, Target::Player(P1));
    settled(&mut state);
    assert_eq!(life(&state, P1), 17);
    assert!(!exists(&state, copy));
    assert_eq!(state.players[0].graveyard, vec![bolt]);
    assert!(!activatable(&mut state, bolt, Q_GRANTED));
}

/// Plays two Q decks through the public JSONL session. Each seat activates
/// the ability Q grants whenever it is offered and otherwise plays lands,
/// casts spells and attacks, breaking ties with a seeded choice: the
/// activation, its hand-exile cost and the copy offer are all encoded, and
/// the game reaches a natural end.
#[test]
fn q_granted_ability_plays_through_the_public_session() {
    use mtg_kernel::limited_session_v1::{CustomCardCountV1, CustomDeckV1, LimitedJsonlServerV1};
    use serde_json::{json, Value};

    let deck = CustomDeckV1 {
        cards: [(Q, 4), (BOLT, 4), ("Mountain", 52)]
            .into_iter()
            .map(|(name, count)| CustomCardCountV1 {
                name: name.into(),
                count,
            })
            .collect(),
        companion: None,
    };
    let rank = |action: &Value| -> u8 {
        let semantic = &action["semantic"];
        match semantic["action_kind"].as_str().unwrap() {
            "activate_ability" if semantic["ability_index"] == u64::from(Q_GRANTED) => 0,
            "play_land" => 1,
            "cast_spell" => 2,
            "choose_attacker_inclusion" | "choose_blocker_inclusion"
                if semantic["include"] == true =>
            {
                3
            }
            "pass" => 10,
            "activate_mana_ability" | "activate_ability" => 11,
            _ => 5,
        }
    };
    let (mut activations, mut cost_choices, mut copy_casts) = (0, 0, 0);
    for seed in [0x5140_0001_u64, 0x5140_0002] {
        let mut server = LimitedJsonlServerV1::new_with_public_shroud_v1();
        let mut request = json!({"schema_version":5,"request_type":"reset","request_id":"reset",
            "decks":[deck.clone(), deck.clone()],"episode_id":seed,"env_seed":seed,
            "max_physical_decisions":65536,"max_policy_steps":65536})
        .to_string();
        let mut random = seed;
        let mut finished = false;
        for index in 0..65536 {
            let reply: Value = serde_json::from_str(&server.handle_line(&request)).unwrap();
            assert_ne!(
                reply["response_type"], "error",
                "seed={seed} step={index}: {reply}"
            );
            if reply["response_type"] == "terminal" {
                assert_eq!(
                    reply["terminal"]["terminal_code"], "natural_game_over",
                    "seed={seed}: {reply}"
                );
                finished = true;
                break;
            }
            let decision = &reply["decision"];
            let actions = decision["legal_actions"].as_array().unwrap();
            let best = actions.iter().map(rank).min().unwrap();
            let tied: Vec<&Value> = actions.iter().filter(|a| rank(a) == best).collect();
            random = random
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let action = tied[((random >> 33) % tied.len() as u64) as usize];
            let semantic = &action["semantic"];
            activations += usize::from(best == 0);
            // Q's hand exile is this deck's only cost choice.
            cost_choices += usize::from(semantic["action_kind"] == "choose_cost_target");
            // The copy offer is sourced by the exiled Lightning Bolt.
            copy_casts += usize::from(
                semantic["action_kind"] == "choose_effect_target"
                    && semantic["source"]["card_db_id"] == u64::from(id(BOLT))
                    && semantic["source"]["zone"] == "Exile",
            );
            request = json!({"schema_version":5,"request_type":"step",
                "request_id":format!("step-{index}"),"episode_id":decision["episode_id"],
                "expected_step":decision["step"],"selected_index":action["selected_index"],
                "selected_action_id":action["stable_id"]})
            .to_string();
        }
        assert!(finished, "seed={seed} did not reach a natural end");
    }
    assert!(
        activations > 0 && cost_choices > 0 && copy_casts > 0,
        "activations {activations}, cost choices {cost_choices}, copy casts {copy_casts}"
    );
}

#[test]
fn q_granted_ability_copy_cast_can_be_paid_by_tapping_an_untapped_land() {
    let (mut state, _, bolt, paid) = q_grants(BOLT);
    // No floating mana: an untapped Mountain is P0's only red source, as in
    // a real game.
    let mountain = put(&mut state, P0, "Mountain", Zone::Battlefield);
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    activate_granted(&mut state, bolt, paid);
    let copy = copy_offer(&mut state, bolt);
    act(&mut state, Action::ChooseEffectTarget(Target::Object(copy)));
    choose_target(&mut state, Target::Player(P1));
    settled(&mut state);
    assert!(
        state.objects.get(mountain).tapped,
        "the Mountain paid {{R}}"
    );
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    assert_eq!(life(&state, P1), 17);
    assert!(!exists(&state, copy));
    assert_eq!(zone(&state, bolt), Zone::Exile);
}

#[test]
fn q_granted_ability_copy_of_lively_dirge_pays_its_spree_surcharge() {
    let (mut state, _, dirge, paid) = q_grants(DIRGE);
    let elves = put(&mut state, P0, ELVES, Zone::Graveyard);
    // {1}{B} + {1} or {2}: the search alone or the return alone, not both.
    pool(&mut state, P0, &[ManaColor::B], 3);
    activate_granted(&mut state, dirge, paid);
    let copy = copy_offer(&mut state, dirge);
    act(&mut state, Action::ChooseEffectTarget(Target::Object(copy)));
    match next(&mut state) {
        Decision::ChooseSpellMode { legal_modes, .. } => {
            assert_eq!(legal_modes, vec![0, 1]);
            act(&mut state, Action::ChooseSpellMode(1));
        }
        other => panic!("Spree mode set of the copy: {other:?}"),
    }
    answer_dirge_return(&mut state, &[elves], Some(elves));
    settled(&mut state);
    assert_eq!(state.players[0].mana_pool, [0; 6], "{{1}}{{B}} plus {{2}}");
    assert_returned(&state, &[elves]);
    assert!(!exists(&state, copy));
    assert_eq!(zone(&state, dirge), Zone::Exile);
}

#[test]
fn q_granted_ability_copy_of_biotech_specialist_is_a_token_with_its_abilities() {
    let (mut state, _, biotech, paid) = q_grants(BIOTECH);
    pool(&mut state, P0, &[ManaColor::R, ManaColor::G], 0);
    activate_granted(&mut state, biotech, paid);
    let copy = copy_offer(&mut state, biotech);
    act(&mut state, Action::ChooseEffectTarget(Target::Object(copy)));
    // The copy resolves, then its entry trigger creates a Lander token.
    settled(&mut state);
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    assert_eq!(named(&state, P0, BIOTECH), vec![copy]);
    assert!(state.objects.get(copy).v4.is_token, "608.3f");
    let landers = named(&state, P0, LANDER);
    assert_eq!(landers.len(), 1);
    // Sacrificing the Lander: the token copy of Biotech Specialist sees it.
    sacrifice_directly(&mut state, landers[0]);
    settle_targeting_opponent(&mut state);
    assert_eq!(life(&state, P1), 18);
    assert_eq!(zone(&state, biotech), Zone::Exile);
}
