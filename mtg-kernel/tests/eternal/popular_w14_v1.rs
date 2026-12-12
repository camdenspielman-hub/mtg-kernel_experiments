//! Rules tests for the December 2026 Standard top-10 lane w14:
//! Jund Sacrifice.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::{
    card_id_by_name, CardCapability, CardType, Keywords, Subtype, CARD_DEFS,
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
