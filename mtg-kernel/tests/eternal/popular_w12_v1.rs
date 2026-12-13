//! Rules tests for the December 2026 Standard top-10 lane w12:
//! Selesnya Aggro counters, Gene Pollinator and The Ooze.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::{card_id_by_name, CardCapability, Keywords, Subtype, CARD_DEFS};
use mtg_kernel::engine::{self, Action, Decision, OptionalCostChoice};
use mtg_kernel::event::{self, ProposedEvent};
use mtg_kernel::ids::{ObjectId, PlayerId};
use mtg_kernel::mana::ManaColor;
use mtg_kernel::state::{GameObject, GameState, ObjectStateV4, Step, Target, Zone};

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

const WARG: &str = "Bejeweled Warg";
const HYDRA: &str = "Guiding Hydra";
const OFFENSE: &str = "Practiced Offense";
const WOLF: &str = "Wolf Token";
const TREASURE: &str = "Treasure Token";
const ELVES: &str = "Llanowar Elves";
const MONGREL: &str = "Wild Mongrel";
const POLLINATOR: &str = "Gene Pollinator";
const MICHELANGELO: &str = "Michelangelo, Weirdness to 11";
const OOZE: &str = "The Ooze";
const MUTAGEN: &str = "Mutagen Token";

const P0: PlayerId = PlayerId::P0;
const P1: PlayerId = PlayerId::P1;

#[test]
fn w12_cards_are_registered() {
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
        0x5046_0000_0000 + 0x1201,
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

fn move_to(state: &mut GameState, object: ObjectId, to: Zone) {
    event::propose_and_commit(state, ProposedEvent::zone_change(object, to));
    assert_eq!(zone(state, object), to);
}

fn counters(state: &GameState, object: ObjectId) -> i32 {
    state.objects.get(object).counters.plus1_plus1
}

fn power_toughness(state: &GameState, object: ObjectId) -> (i32, i32) {
    (
        engine::effective_power(state, object),
        engine::effective_toughness(state, object),
    )
}

fn keyword(state: &GameState, object: ObjectId, keyword: Keywords) -> bool {
    engine::has_effective_keyword(state, object, keyword)
}

fn life(state: &GameState, player: PlayerId) -> i32 {
    state.players[player.index()].life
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

fn castable(state: &mut GameState, spell: ObjectId) -> bool {
    priority(state).0.contains(&spell)
}

fn cast(state: &mut GameState, spell: ObjectId) {
    assert!(castable(state, spell), "{spell:?} castable");
    act(state, Action::CastSpell(spell));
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

/// Trample: assign as little as possible to creatures, the rest to the
/// player.
fn trample_answer(recipient: Target) -> Action {
    Action::ChooseCombatDamageRange {
        upper_half: matches!(recipient, Target::Player(_)),
    }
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
        Decision::ChooseTriggerMode { legal_modes, .. } => {
            Action::ChooseTriggerMode(legal_modes[0])
        }
        Decision::ChooseOptionalCost { .. } => {
            Action::ChooseOptionalCost(OptionalCostChoice::Decline)
        }
        Decision::Discard { count, choices, .. } => {
            Action::Discard(choices.into_iter().take(count as usize).collect())
        }
        other => panic!("unexpected choice: {other:?}"),
    }
}

/// Plays on, answering with `answer` first and defaults otherwise, until
/// `stop` holds for the world after a decision is issued.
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
            Decision::ChooseCombatDamageRange { recipient, .. } => trample_answer(recipient),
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

#[test]
fn w12_batch_one_definitions_are_full() {
    for name in [WARG, HYDRA, OFFENSE] {
        assert_eq!(
            CARD_DEFS[id(name) as usize].capability,
            CardCapability::Full,
            "{name}"
        );
    }
    let warg = &CARD_DEFS[id(WARG) as usize];
    assert!(warg.keywords.has(Keywords::TRAMPLE));
    assert!(warg.subtypes.contains(&Subtype::Wolf));
    assert_eq!((warg.power, warg.toughness), (Some(3), Some(2)));
    let hydra = &CARD_DEFS[id(HYDRA) as usize];
    assert_eq!(hydra.cost.x_count, 1);
    assert_eq!((hydra.power, hydra.toughness), (Some(1), Some(0)));
    assert!(CARD_DEFS[id(OFFENSE) as usize].flashback.is_some());
}

// ---- Bejeweled Warg -------------------------------------------------------------

/// Attacks with `attackers`, the defender blocking with `blocks`, and plays
/// on to Bejeweled Warg's mode choice. Returns its legal modes.
fn attack_to_warg_mode(
    state: &mut GameState,
    attackers: Vec<ObjectId>,
    blocks: Vec<(ObjectId, ObjectId)>,
) -> Vec<u8> {
    pass_until(state, |s| s.step == Step::DeclareAttackers);
    act(state, Action::DeclareAttackers(attackers));
    let mut blocks = Some(blocks);
    for _ in 0..200 {
        match next(state) {
            Decision::ChooseTriggerMode {
                player,
                mode_count,
                legal_modes,
                ..
            } => {
                assert_eq!((player, mode_count), (P0, 2));
                return legal_modes;
            }
            Decision::DeclareBlockers { .. } => act(
                state,
                Action::DeclareBlockers(blocks.take().unwrap_or_default()),
            ),
            Decision::ChooseCombatDamageRange { recipient, .. } => {
                act(state, trample_answer(recipient))
            }
            Decision::OrderTriggers { pending, .. } => {
                act(state, Action::OrderTriggers((0..pending.len()).collect()))
            }
            Decision::CastSpellOrPass { .. } => {
                assert_ne!(state.step, Step::Main2, "combat ended without the trigger");
                act(state, Action::Pass)
            }
            other => panic!("unexpected decision {other:?}"),
        }
    }
    panic!("no Bejeweled Warg trigger");
}

#[test]
fn bejeweled_warg_puts_a_counter_on_target_wolf_you_control() {
    let mut state = plains();
    let warg = put(&mut state, P0, WARG, Zone::Battlefield);
    let wolf = put(&mut state, P0, WOLF, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let their_wolf = put(&mut state, P1, WOLF, Zone::Battlefield);
    state.objects.get_mut(their_wolf).tapped = true;
    let modes = attack_to_warg_mode(&mut state, vec![warg], Vec::new());
    assert_eq!(modes, vec![0, 1]);
    assert_eq!(life(&state, P1), 17);
    act(&mut state, Action::ChooseTriggerMode(0));
    // "Target Wolf you control": the Warg itself or the Wolf token, never a
    // non-Wolf creature or an opponent's Wolf.
    match next(&mut state) {
        Decision::ChooseTargets { legal_targets, .. } => {
            assert!(legal_targets.contains(&Target::Object(warg)));
            assert!(legal_targets.contains(&Target::Object(wolf)));
            assert!(!legal_targets.contains(&Target::Object(elves)));
            assert!(!legal_targets.contains(&Target::Object(their_wolf)));
        }
        other => panic!("expected the Wolf target, got {other:?}"),
    }
    act(&mut state, Action::ChooseTarget(Target::Object(wolf)));
    settled(&mut state);
    assert_eq!(counters(&state, wolf), 1);
    assert_eq!(power_toughness(&state, wolf), (3, 3));
    assert_eq!(counters(&state, warg), 0);
    assert_eq!(counters(&state, their_wolf), 0);
    assert!(named(&state, P0, TREASURE).is_empty());
}

#[test]
fn bejeweled_warg_can_create_a_treasure_instead() {
    let mut state = plains();
    let warg = put(&mut state, P0, WARG, Zone::Battlefield);
    let modes = attack_to_warg_mode(&mut state, vec![warg], Vec::new());
    assert_eq!(modes, vec![0, 1]);
    act(&mut state, Action::ChooseTriggerMode(1));
    settled(&mut state);
    assert_eq!(named(&state, P0, TREASURE).len(), 1);
    assert!(named(&state, P1, TREASURE).is_empty());
    assert_eq!(counters(&state, warg), 0);
    assert_eq!(life(&state, P1), 17);
}

#[test]
fn bejeweled_warg_tramples_over_a_blocker_and_triggers_after_dying() {
    let mut state = plains();
    let warg = put(&mut state, P0, WARG, Zone::Battlefield);
    let mongrel = put(&mut state, P1, MONGREL, Zone::Battlefield);
    // Lethal to the 2/2 blocker, one tramples over; the blocker's two
    // damage kills the Warg before its trigger is put on the stack, so no
    // Wolf is left to target and only the Treasure mode is legal.
    let modes = attack_to_warg_mode(&mut state, vec![warg], vec![(mongrel, warg)]);
    assert_eq!(life(&state, P1), 19, "one damage trampled over");
    assert_eq!(zone(&state, warg), Zone::Graveyard);
    assert_eq!(zone(&state, mongrel), Zone::Graveyard);
    assert_eq!(modes, vec![1]);
    act(&mut state, Action::ChooseTriggerMode(1));
    settled(&mut state);
    assert_eq!(named(&state, P0, TREASURE).len(), 1);
}

#[test]
fn bejeweled_warg_blocked_without_excess_damage_does_not_trigger() {
    let mut state = plains();
    let warg = put(&mut state, P0, WARG, Zone::Battlefield);
    let angler = put(&mut state, P1, "Gurmag Angler", Zone::Battlefield);
    pass_until(&mut state, |s| s.step == Step::DeclareAttackers);
    act(&mut state, Action::DeclareAttackers(vec![warg]));
    run_until(
        &mut state,
        |s| s.step == Step::Main2,
        |_, decision| match decision {
            Decision::DeclareBlockers { .. } => Some(Action::DeclareBlockers(vec![(angler, warg)])),
            Decision::ChooseTriggerMode { .. } => panic!("no damage to a player"),
            _ => None,
        },
    );
    assert_eq!(life(&state, P1), 20);
    assert!(named(&state, P0, TREASURE).is_empty());
}

#[test]
fn bejeweled_warg_counter_does_nothing_when_its_target_wolf_leaves() {
    let mut state = plains();
    let warg = put(&mut state, P0, WARG, Zone::Battlefield);
    let other = put(&mut state, P0, WARG, Zone::Battlefield);
    attack_to_warg_mode(&mut state, vec![warg], Vec::new());
    act(&mut state, Action::ChooseTriggerMode(0));
    choose_target(&mut state, Target::Object(other));
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    // Leaves and returns: a new object the trigger no longer targets.
    move_to(&mut state, other, Zone::Graveyard);
    move_to(&mut state, other, Zone::Battlefield);
    settled(&mut state);
    assert!(state.stack.is_empty());
    assert_eq!(counters(&state, other), 0);
    assert_eq!(counters(&state, warg), 0);
    assert!(named(&state, P0, TREASURE).is_empty());
}

// ---- Guiding Hydra --------------------------------------------------------------

/// Casts Guiding Hydra from P0's hand with X = `x`, then lets it resolve.
fn cast_hydra(state: &mut GameState, x: u16) -> ObjectId {
    let hydra = put(state, P0, HYDRA, Zone::Hand);
    cast(state, hydra);
    while let Some(decision) = settle(state) {
        match decision {
            Decision::ChooseEffectOption { .. } => act(state, Action::ChooseEffectOption(x)),
            other => panic!("expected X, got {other:?}"),
        }
    }
    hydra
}

#[test]
fn guiding_hydra_enters_with_x_counters() {
    let mut state = plains();
    pool(&mut state, P0, &[ManaColor::W], 3);
    let hydra = cast_hydra(&mut state, 3);
    assert_eq!(zone(&state, hydra), Zone::Battlefield);
    assert_eq!(counters(&state, hydra), 3);
    assert_eq!(power_toughness(&state, hydra), (4, 3));
    assert_eq!(state.players[0].mana_pool, [0; 6], "paid {{3}}{{W}}");
}

#[test]
fn guiding_hydra_cast_with_x_zero_dies_as_a_one_zero() {
    let mut state = plains();
    pool(&mut state, P0, &[ManaColor::W], 0);
    let hydra = cast_hydra(&mut state, 0);
    assert_eq!(zone(&state, hydra), Zone::Graveyard);
}

/// Plays P0's turn on to the Hydra's beginning-of-combat choice and returns
/// its candidates, or `None` if combat began without one.
fn hydra_choice(state: &mut GameState) -> Option<Vec<Target>> {
    for _ in 0..200 {
        match next(state) {
            Decision::ChooseEffectTargets {
                player,
                legal_targets,
                can_finish,
                ..
            } => {
                assert_eq!(player, P0);
                assert!(can_finish, "the removal is optional");
                return Some(legal_targets);
            }
            Decision::DeclareAttackers { .. } => return None,
            Decision::OrderTriggers { pending, .. } => {
                act(state, Action::OrderTriggers((0..pending.len()).collect()))
            }
            Decision::CastSpellOrPass { .. } => act(state, Action::Pass),
            other => panic!("unexpected decision {other:?}"),
        }
    }
    panic!("never reached combat");
}

#[test]
fn guiding_hydra_moves_a_counter_onto_each_other_creature_you_control() {
    let mut state = plains();
    let hydra = put(&mut state, P0, HYDRA, Zone::Battlefield);
    state.objects.get_mut(hydra).counters.plus1_plus1 = 2;
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mongrel = put(&mut state, P0, MONGREL, Zone::Battlefield);
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    let candidates = hydra_choice(&mut state).expect("the Hydra's trigger");
    assert_eq!(state.step, Step::BeginCombat);
    assert_eq!(candidates, vec![Target::Object(hydra)]);
    act(
        &mut state,
        Action::ChooseEffectTarget(Target::Object(hydra)),
    );
    settled(&mut state);
    assert_eq!(counters(&state, hydra), 1);
    assert_eq!(power_toughness(&state, hydra), (2, 1));
    assert_eq!(counters(&state, elves), 1);
    assert_eq!(counters(&state, mongrel), 1);
    assert_eq!(counters(&state, theirs), 0, "only creatures you control");
}

#[test]
fn guiding_hydra_may_decline_to_remove_a_counter() {
    let mut state = plains();
    let hydra = put(&mut state, P0, HYDRA, Zone::Battlefield);
    state.objects.get_mut(hydra).counters.plus1_plus1 = 2;
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    hydra_choice(&mut state).expect("the Hydra's trigger");
    act(&mut state, Action::FinishEffectSelection);
    settled(&mut state);
    assert_eq!(counters(&state, hydra), 2);
    assert_eq!(counters(&state, elves), 0);
}

#[test]
fn guiding_hydra_removing_its_last_counter_still_counts_and_it_dies() {
    let mut state = plains();
    let hydra = put(&mut state, P0, HYDRA, Zone::Battlefield);
    state.objects.get_mut(hydra).counters.plus1_plus1 = 1;
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    hydra_choice(&mut state).expect("the Hydra's trigger");
    act(
        &mut state,
        Action::ChooseEffectTarget(Target::Object(hydra)),
    );
    settled(&mut state);
    assert_eq!(counters(&state, elves), 1);
    assert_eq!(zone(&state, hydra), Zone::Graveyard, "a 1/0 dies");
}

#[test]
fn guiding_hydra_offers_nothing_once_it_left_the_battlefield() {
    let mut state = plains();
    let hydra = put(&mut state, P0, HYDRA, Zone::Battlefield);
    state.objects.get_mut(hydra).counters.plus1_plus1 = 2;
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    // The trigger goes on the stack at the beginning of combat.
    pass_until(&mut state, |s| {
        s.step == Step::BeginCombat && !s.stack.is_empty()
    });
    assert_eq!(state.stack.len(), 1);
    // In response the Hydra leaves and comes back as a new object.
    move_to(&mut state, hydra, Zone::Graveyard);
    move_to(&mut state, hydra, Zone::Battlefield);
    state.objects.get_mut(hydra).counters.plus1_plus1 = 2;
    settled(&mut state);
    assert_eq!(counters(&state, hydra), 2);
    assert_eq!(counters(&state, elves), 0);
}

#[test]
fn guiding_hydra_triggers_only_at_the_beginning_of_your_combat() {
    let mut state = plains();
    state.active_player = P1;
    state.priority_player = P1;
    let hydra = put(&mut state, P0, HYDRA, Zone::Battlefield);
    state.objects.get_mut(hydra).counters.plus1_plus1 = 2;
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    run_until(
        &mut state,
        |s| s.step == Step::Main2,
        |_, decision| match decision {
            Decision::ChooseEffectTargets { .. } => panic!("not on the opponent's turn"),
            _ => None,
        },
    );
    assert_eq!(state.active_player, P1);
    assert_eq!(counters(&state, hydra), 2);
    assert_eq!(counters(&state, elves), 0);
}

// ---- Practiced Offense ----------------------------------------------------------

/// Casts Practiced Offense (from hand or, by flashback, from the
/// graveyard) targeting `player` then `creature`.
fn cast_offense(state: &mut GameState, offense: ObjectId, player: PlayerId, creature: ObjectId) {
    cast(state, offense);
    choose_target(state, Target::Player(player));
    choose_target(state, Target::Object(creature));
}

/// Resolves Practiced Offense, answering the keyword choice with `option`
/// (0 is double strike, 1 lifelink).
fn resolve_offense(state: &mut GameState, option: u16) {
    match settle(state) {
        Some(Decision::ChooseEffectOption {
            player,
            option_count,
            ..
        }) => assert_eq!((player, option_count), (P0, 2)),
        other => panic!("expected the keyword choice, got {other:?}"),
    }
    act(state, Action::ChooseEffectOption(option));
    settled(state);
}

#[test]
fn practiced_offense_counters_target_players_creatures_and_grants_double_strike() {
    let mut state = plains();
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mongrel = put(&mut state, P0, MONGREL, Zone::Battlefield);
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    let bogle = put(&mut state, P1, "Slippery Bogle", Zone::Battlefield);
    let offense = put(&mut state, P0, OFFENSE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 2);
    cast(&mut state, offense);
    // Any player, then any creature (but not an opponent's hexproof one).
    match next(&mut state) {
        Decision::ChooseTargets { legal_targets, .. } => {
            assert!(legal_targets.contains(&Target::Player(P0)));
            assert!(legal_targets.contains(&Target::Player(P1)));
        }
        other => panic!("expected the player target, got {other:?}"),
    }
    act(&mut state, Action::ChooseTarget(Target::Player(P0)));
    match next(&mut state) {
        Decision::ChooseTargets { legal_targets, .. } => {
            assert!(legal_targets.contains(&Target::Object(mongrel)));
            assert!(legal_targets.contains(&Target::Object(theirs)));
            assert!(!legal_targets.contains(&Target::Object(bogle)));
        }
        other => panic!("expected the creature target, got {other:?}"),
    }
    act(&mut state, Action::ChooseTarget(Target::Object(mongrel)));
    resolve_offense(&mut state, 0);
    assert_eq!(counters(&state, elves), 1);
    assert_eq!(counters(&state, mongrel), 1);
    assert_eq!(counters(&state, theirs), 0);
    assert_eq!(counters(&state, bogle), 0);
    assert!(keyword(&state, mongrel, Keywords::DOUBLE_STRIKE));
    assert!(!keyword(&state, mongrel, Keywords::LIFELINK));
    assert!(!keyword(&state, elves, Keywords::DOUBLE_STRIKE));
    assert_eq!(zone(&state, offense), Zone::Graveyard);
    // Until end of turn only; the counters stay.
    pass_until(&mut state, |s| {
        s.active_player == P1 && s.step == Step::Main1
    });
    assert!(!keyword(&state, mongrel, Keywords::DOUBLE_STRIKE));
    assert_eq!(counters(&state, mongrel), 1);
}

#[test]
fn practiced_offense_can_target_an_opponent_and_grant_lifelink() {
    let mut state = plains();
    let mine = put(&mut state, P0, MONGREL, Zone::Battlefield);
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    let other = put(&mut state, P1, MONGREL, Zone::Battlefield);
    let offense = put(&mut state, P0, OFFENSE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 2);
    cast_offense(&mut state, offense, P1, mine);
    resolve_offense(&mut state, 1);
    assert_eq!(counters(&state, theirs), 1);
    assert_eq!(counters(&state, other), 1);
    assert_eq!(counters(&state, mine), 0);
    assert!(keyword(&state, mine, Keywords::LIFELINK));
    assert!(!keyword(&state, mine, Keywords::DOUBLE_STRIKE));
}

#[test]
fn practiced_offense_still_counters_when_its_creature_target_is_gone() {
    let mut state = plains();
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mongrel = put(&mut state, P0, MONGREL, Zone::Battlefield);
    let offense = put(&mut state, P0, OFFENSE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 2);
    cast_offense(&mut state, offense, P0, mongrel);
    priority(&mut state);
    // The creature target leaves and returns as a new object.
    move_to(&mut state, mongrel, Zone::Graveyard);
    move_to(&mut state, mongrel, Zone::Battlefield);
    // No keyword choice: the creature target is illegal.
    settled(&mut state);
    assert_eq!(counters(&state, elves), 1);
    assert_eq!(counters(&state, mongrel), 1, "still a creature P0 controls");
    assert!(!keyword(&state, mongrel, Keywords::DOUBLE_STRIKE));
    assert!(!keyword(&state, mongrel, Keywords::LIFELINK));
    assert_eq!(zone(&state, offense), Zone::Graveyard);
}

#[test]
fn practiced_offense_grants_the_keyword_when_its_player_target_is_illegal() {
    let mut state = plains();
    let mine = put(&mut state, P0, MONGREL, Zone::Battlefield);
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    let offense = put(&mut state, P0, OFFENSE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 2);
    cast_offense(&mut state, offense, P1, mine);
    priority(&mut state);
    // The targeted opponent gains hexproof before it resolves.
    put(&mut state, P1, "Leyline of Sanctity", Zone::Battlefield);
    resolve_offense(&mut state, 0);
    assert_eq!(counters(&state, theirs), 0);
    assert_eq!(counters(&state, mine), 0);
    assert!(keyword(&state, mine, Keywords::DOUBLE_STRIKE));
}

#[test]
fn practiced_offense_has_flashback_one_white() {
    let mut state = plains();
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let offense = put(&mut state, P0, OFFENSE, Zone::Graveyard);
    // Flashback {1}{W}: not without white mana.
    pool(&mut state, P0, &[ManaColor::G], 1);
    assert!(!castable(&mut state, offense));
    state.players[0].mana_pool = [0; 6];
    pool(&mut state, P0, &[ManaColor::W], 1);
    cast_offense(&mut state, offense, P0, elves);
    resolve_offense(&mut state, 1);
    assert_eq!(counters(&state, elves), 1);
    assert!(keyword(&state, elves, Keywords::LIFELINK));
    assert_eq!(zone(&state, offense), Zone::Exile, "flashback exiles it");
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    assert!(!castable(&mut state, offense));
}

#[test]
fn w12_batch_two_definitions_are_full() {
    for name in [POLLINATOR, MICHELANGELO, OOZE, MUTAGEN] {
        assert_eq!(
            CARD_DEFS[id(name) as usize].capability,
            CardCapability::Full,
            "{name}"
        );
    }
    let pollinator = &CARD_DEFS[id(POLLINATOR) as usize];
    assert_eq!((pollinator.power, pollinator.toughness), (Some(1), Some(2)));
    let michelangelo = &CARD_DEFS[id(MICHELANGELO) as usize];
    assert_eq!(
        (michelangelo.power, michelangelo.toughness),
        (Some(1), Some(1))
    );
    assert!(CARD_DEFS[id(OOZE) as usize].power.is_none());
}

fn mana(state: &GameState, player: PlayerId, color: ManaColor) -> u8 {
    state.players[player.index()].mana_pool[color.pool_index()]
}

fn activatable(state: &mut GameState, object: ObjectId, index: u8) -> bool {
    priority(state).1.contains(&(object, index))
}

// ---- Gene Pollinator --------------------------------------------------------------

#[test]
fn gene_pollinator_taps_itself_and_another_untapped_permanent_for_any_color() {
    let mut state = plains();
    let pollinator = put(&mut state, P0, POLLINATOR, Zone::Battlefield);
    let land = put(&mut state, P0, "Plains", Zone::Battlefield);
    let treasure = put(&mut state, P0, TREASURE, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let tapped = put(&mut state, P0, "Plains", Zone::Battlefield);
    state.objects.get_mut(tapped).tapped = true;
    let opposing = put(&mut state, P1, "Plains", Zone::Battlefield);
    next(&mut state);

    // The other permanent must be named, and must be an untapped permanent
    // other than the Pollinator that its controller controls.
    assert!(engine::step(
        &mut state.clone(),
        Action::ActivateManaAbilityChoice(pollinator, ManaColor::G)
    )
    .is_err());
    for bad in [pollinator, tapped, opposing] {
        assert!(
            engine::step(
                &mut state.clone(),
                Action::ActivateManaAbilityWithCostTarget(pollinator, ManaColor::G, bad)
            )
            .is_err(),
            "{}",
            state.objects.get(bad).name
        );
    }
    for color in [
        ManaColor::W,
        ManaColor::U,
        ManaColor::B,
        ManaColor::R,
        ManaColor::G,
    ] {
        let mut branch = state.clone();
        act(
            &mut branch,
            Action::ActivateManaAbilityWithCostTarget(pollinator, color, land),
        );
        assert_eq!(mana(&branch, P0, color), 1, "{color:?}");
        assert!(branch.objects.get(pollinator).tapped);
        assert!(branch.objects.get(land).tapped);
        assert!(!branch.objects.get(treasure).tapped);
        assert!(!branch.objects.get(elves).tapped);
    }
    // Any permanent: a noncreature artifact, or a creature that is
    // summoning sick (tapping it is not its own {T} cost).
    let mut branch = state.clone();
    act(
        &mut branch,
        Action::ActivateManaAbilityWithCostTarget(pollinator, ManaColor::B, treasure),
    );
    assert_eq!(mana(&branch, P0, ManaColor::B), 1);
    assert!(branch.objects.get(treasure).tapped);
    assert_eq!(zone(&branch, treasure), Zone::Battlefield, "only tapped");
    state.objects.get_mut(elves).summoning_sick = true;
    act(
        &mut state,
        Action::ActivateManaAbilityWithCostTarget(pollinator, ManaColor::R, elves),
    );
    assert_eq!(mana(&state, P0, ManaColor::R), 1);
    assert!(state.objects.get(elves).tapped);
    // Once tapped it can't pay again.
    assert!(engine::step(
        &mut state.clone(),
        Action::ActivateManaAbilityWithCostTarget(pollinator, ManaColor::R, land)
    )
    .is_err());
}

#[test]
fn gene_pollinator_needs_its_own_tap_and_another_untapped_permanent() {
    let mut state = plains();
    let pollinator = put(&mut state, P0, POLLINATOR, Zone::Battlefield);
    let land = put(&mut state, P0, "Plains", Zone::Battlefield);
    next(&mut state);
    // A summoning-sick Pollinator can't pay {T}.
    state.objects.get_mut(pollinator).summoning_sick = true;
    assert!(engine::step(
        &mut state.clone(),
        Action::ActivateManaAbilityWithCostTarget(pollinator, ManaColor::G, land)
    )
    .is_err());
    state.objects.get_mut(pollinator).summoning_sick = false;
    // Nothing else untapped to tap.
    state.objects.get_mut(land).tapped = true;
    let theirs = put(&mut state, P1, "Plains", Zone::Battlefield);
    for other in [land, theirs] {
        assert!(engine::step(
            &mut state.clone(),
            Action::ActivateManaAbilityWithCostTarget(pollinator, ManaColor::G, other)
        )
        .is_err());
    }
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    state.objects.get_mut(land).tapped = false;
    act(
        &mut state,
        Action::ActivateManaAbilityWithCostTarget(pollinator, ManaColor::W, land),
    );
    assert_eq!(mana(&state, P0, ManaColor::W), 1);
}

// ---- Mutagen Token ------------------------------------------------------------------

/// Activates `mutagen` (paying {1} from the pool) targeting `target`, up to
/// the ability waiting on the stack.
fn activate_mutagen(state: &mut GameState, mutagen: ObjectId, target: ObjectId) {
    assert!(activatable(state, mutagen, 0), "Mutagen activatable");
    act(state, Action::ActivateAbility(mutagen, 0));
    choose_target(state, Target::Object(target));
    priority(state);
    assert_eq!(state.stack.len(), 1);
}

#[test]
fn mutagen_token_pays_one_taps_and_sacrifices_for_a_counter_on_target_creature() {
    let mut state = plains();
    let mutagen = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    let land = put(&mut state, P0, "Plains", Zone::Battlefield);
    state.objects.get_mut(land).tapped = true;
    assert!(!activatable(&mut state, mutagen, 0), "{{1}} unpaid");
    pool(&mut state, P0, &[], 1);
    state.objects.get_mut(mutagen).tapped = true;
    assert!(!activatable(&mut state, mutagen, 0), "{{T}} in the cost");
    state.objects.get_mut(mutagen).tapped = false;
    // Any target creature, an opponent's included; not a land.
    act(&mut state, Action::ActivateAbility(mutagen, 0));
    let Decision::ChooseTargets { legal_targets, .. } = next(&mut state) else {
        panic!("target decision")
    };
    assert!(legal_targets.contains(&Target::Object(theirs)));
    assert!(!legal_targets.contains(&Target::Object(land)));
    assert!(!legal_targets.contains(&Target::Object(mutagen)));
    act(&mut state, Action::ChooseTarget(Target::Object(theirs)));
    priority(&mut state);
    assert_ne!(
        zone(&state, mutagen),
        Zone::Battlefield,
        "sacrificed as a cost"
    );
    assert_eq!(state.players[0].mana_pool, [0; 6], "{{1}} paid");
    settled(&mut state);
    assert_eq!(counters(&state, theirs), 1);
    assert_eq!(power_toughness(&state, theirs), (2, 2));
}

#[test]
fn mutagen_token_activates_only_as_a_sorcery() {
    let mut state = plains();
    let first = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    let second = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    pool(&mut state, P0, &[], 2);
    activate_mutagen(&mut state, first, elves);
    // Not while the first ability is on the stack.
    assert!(!activatable(&mut state, second, 0));
    settled(&mut state);
    assert_eq!(counters(&state, elves), 1);
    assert!(activatable(&mut state, second, 0));
    // Not outside a main phase of its controller's turn.
    pass_until(&mut state, |s| s.step == Step::BeginCombat);
    pool(&mut state, P0, &[], 1);
    assert!(!activatable(&mut state, second, 0));
    assert!(named(&state, P0, MUTAGEN).contains(&second));
}

#[test]
fn mutagen_target_gone_does_nothing() {
    let mut state = plains();
    let mutagen = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    pool(&mut state, P0, &[], 1);
    activate_mutagen(&mut state, mutagen, elves);
    move_to(&mut state, elves, Zone::Hand);
    settled(&mut state);
    assert_eq!(counters(&state, elves), 0);
    assert_ne!(zone(&state, mutagen), Zone::Battlefield);
}

// ---- Michelangelo, Weirdness to 11 -----------------------------------------------------

#[test]
fn michelangelo_enters_and_creates_a_mutagen() {
    let mut state = plains();
    let michelangelo = put(&mut state, P0, MICHELANGELO, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 1);
    cast(&mut state, michelangelo);
    settled(&mut state);
    assert_eq!(zone(&state, michelangelo), Zone::Battlefield);
    assert_eq!(power_toughness(&state, michelangelo), (1, 1));
    assert_eq!(named(&state, P0, MUTAGEN).len(), 1);
    assert!(named(&state, P1, MUTAGEN).is_empty());
    assert_eq!(state.players[0].mana_pool, [0; 6], "paid {{1}}{{G}}");
}

#[test]
fn michelangelo_adds_one_to_counters_put_on_creatures_you_control() {
    let mut state = plains();
    let michelangelo = put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    let first = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    let second = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    pool(&mut state, P0, &[], 2);
    activate_mutagen(&mut state, first, elves);
    settled(&mut state);
    assert_eq!(counters(&state, elves), 2, "one plus one");
    activate_mutagen(&mut state, second, theirs);
    settled(&mut state);
    assert_eq!(counters(&state, theirs), 1, "not a creature you control");
    assert_eq!(counters(&state, michelangelo), 0);
}

#[test]
fn michelangelo_adds_one_to_each_creature_an_effect_puts_counters_on() {
    let mut state = plains();
    let michelangelo = put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mongrel = put(&mut state, P0, MONGREL, Zone::Battlefield);
    let offense = put(&mut state, P0, OFFENSE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 2);
    cast_offense(&mut state, offense, P0, mongrel);
    resolve_offense(&mut state, 0);
    for creature in [michelangelo, elves, mongrel] {
        assert_eq!(counters(&state, creature), 2);
    }

    // Guiding Hydra's combat trigger: each other creature gets two, and
    // removing a counter is not affected.
    let mut state = plains();
    let michelangelo = put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    let hydra = put(&mut state, P0, HYDRA, Zone::Battlefield);
    state.objects.get_mut(hydra).counters.plus1_plus1 = 2;
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    hydra_choice(&mut state).expect("the Hydra's trigger");
    act(
        &mut state,
        Action::ChooseEffectTarget(Target::Object(hydra)),
    );
    settled(&mut state);
    assert_eq!(counters(&state, hydra), 1);
    assert_eq!(counters(&state, elves), 2);
    assert_eq!(counters(&state, michelangelo), 2);
    assert_eq!(counters(&state, theirs), 0);
}

#[test]
fn michelangelo_adds_one_to_counters_a_creature_enters_with() {
    let mut state = plains();
    put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    pool(&mut state, P0, &[ManaColor::W], 2);
    let hydra = cast_hydra(&mut state, 2);
    assert_eq!(zone(&state, hydra), Zone::Battlefield);
    assert_eq!(counters(&state, hydra), 3);
    assert_eq!(power_toughness(&state, hydra), (4, 3));

    // No counters: nothing to replace, and X = 0 still dies.
    let mut state = plains();
    put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    pool(&mut state, P0, &[ManaColor::W], 0);
    let hydra = cast_hydra(&mut state, 0);
    assert_eq!(zone(&state, hydra), Zone::Graveyard);

    // An opponent's Michelangelo does not apply to your creature.
    let mut state = plains();
    put(&mut state, P1, MICHELANGELO, Zone::Battlefield);
    pool(&mut state, P0, &[ManaColor::W], 2);
    let hydra = cast_hydra(&mut state, 2);
    assert_eq!(counters(&state, hydra), 2);
}

#[test]
fn michelangelo_applies_for_its_controller_whoever_places_the_counters() {
    let mut state = plains();
    put(&mut state, P1, MICHELANGELO, Zone::Battlefield);
    let mine = put(&mut state, P0, ELVES, Zone::Battlefield);
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    let first = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    let second = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    pool(&mut state, P0, &[], 2);
    activate_mutagen(&mut state, first, mine);
    settled(&mut state);
    assert_eq!(counters(&state, mine), 1);
    activate_mutagen(&mut state, second, theirs);
    settled(&mut state);
    assert_eq!(counters(&state, theirs), 2, "a creature P1 controls");
}

#[test]
fn michelangelo_stops_applying_once_it_leaves() {
    let mut state = plains();
    let michelangelo = put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mutagen = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    move_to(&mut state, michelangelo, Zone::Graveyard);
    pool(&mut state, P0, &[], 1);
    activate_mutagen(&mut state, mutagen, elves);
    settled(&mut state);
    assert_eq!(counters(&state, elves), 1);
}

// ---- The Ooze -------------------------------------------------------------------------

#[test]
fn the_ooze_creates_a_mutagen_for_each_counter_on_a_creature_that_dies() {
    let mut state = plains();
    let ooze = put(&mut state, P0, OOZE, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    state.objects.get_mut(elves).counters.plus1_plus1 = 2;
    move_to(&mut state, elves, Zone::Graveyard);
    settled(&mut state);
    assert_eq!(named(&state, P0, MUTAGEN).len(), 2);
    assert!(named(&state, P1, MUTAGEN).is_empty());
    assert!(!state.objects.get(ooze).tapped);
}

#[test]
fn the_ooze_triggers_on_exile_and_bounce_too() {
    let mut state = plains();
    put(&mut state, P0, OOZE, Zone::Battlefield);
    let exiled = put(&mut state, P0, ELVES, Zone::Battlefield);
    state.objects.get_mut(exiled).counters.plus1_plus1 = 1;
    let bounced = put(&mut state, P0, MONGREL, Zone::Battlefield);
    state.objects.get_mut(bounced).counters.plus1_plus1 = 3;
    move_to(&mut state, exiled, Zone::Exile);
    settled(&mut state);
    assert_eq!(named(&state, P0, MUTAGEN).len(), 1);
    move_to(&mut state, bounced, Zone::Hand);
    settled(&mut state);
    assert_eq!(named(&state, P0, MUTAGEN).len(), 4);
}

#[test]
fn the_ooze_ignores_creatures_without_counters_and_other_players_creatures() {
    let mut state = plains();
    let ooze = put(&mut state, P0, OOZE, Zone::Battlefield);
    let bare = put(&mut state, P0, ELVES, Zone::Battlefield);
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    state.objects.get_mut(theirs).counters.plus1_plus1 = 2;
    move_to(&mut state, bare, Zone::Graveyard);
    move_to(&mut state, theirs, Zone::Graveyard);
    settled(&mut state);
    assert!(named(&state, P0, MUTAGEN).is_empty());
    assert!(named(&state, P1, MUTAGEN).is_empty());

    // Only from the battlefield.
    move_to(&mut state, ooze, Zone::Graveyard);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    state.objects.get_mut(elves).counters.plus1_plus1 = 2;
    move_to(&mut state, elves, Zone::Graveyard);
    settled(&mut state);
    assert!(named(&state, P0, MUTAGEN).is_empty());
}

#[test]
fn the_ooze_and_michelangelo_make_mutagens_that_feed_each_other() {
    let mut state = plains();
    put(&mut state, P0, OOZE, Zone::Battlefield);
    put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mutagen = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    pool(&mut state, P0, &[], 1);
    activate_mutagen(&mut state, mutagen, elves);
    settled(&mut state);
    assert_eq!(counters(&state, elves), 2);
    move_to(&mut state, elves, Zone::Graveyard);
    settled(&mut state);
    assert_eq!(named(&state, P0, MUTAGEN).len(), 2);
}

#[test]
fn the_ooze_taps_to_exile_target_card_from_a_graveyard_and_create_a_mutagen() {
    let mut state = plains();
    let ooze = put(&mut state, P0, OOZE, Zone::Battlefield);
    let mine = put(&mut state, P0, ELVES, Zone::Graveyard);
    let theirs = put(&mut state, P1, MONGREL, Zone::Graveyard);
    let in_hand = put(&mut state, P1, ELVES, Zone::Hand);
    // An artifact taps the turn it arrives.
    state.objects.get_mut(ooze).summoning_sick = true;
    assert!(activatable(&mut state, ooze, 0));
    act(&mut state, Action::ActivateAbility(ooze, 0));
    let Decision::ChooseTargets { legal_targets, .. } = next(&mut state) else {
        panic!("target decision")
    };
    assert!(legal_targets.contains(&Target::Object(mine)));
    assert!(legal_targets.contains(&Target::Object(theirs)));
    assert!(!legal_targets.contains(&Target::Object(in_hand)));
    act(&mut state, Action::ChooseTarget(Target::Object(theirs)));
    settled(&mut state);
    assert!(state.objects.get(ooze).tapped);
    assert_eq!(zone(&state, theirs), Zone::Exile);
    assert_eq!(zone(&state, mine), Zone::Graveyard);
    assert_eq!(named(&state, P0, MUTAGEN).len(), 1);
    assert!(!activatable(&mut state, ooze, 0), "tapped");
}

#[test]
fn the_ooze_makes_no_mutagen_when_its_target_left_the_graveyard() {
    let mut state = plains();
    let ooze = put(&mut state, P0, OOZE, Zone::Battlefield);
    let card = put(&mut state, P1, MONGREL, Zone::Graveyard);
    act(&mut state, Action::ActivateAbility(ooze, 0));
    choose_target(&mut state, Target::Object(card));
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    move_to(&mut state, card, Zone::Hand);
    settled(&mut state);
    assert_eq!(zone(&state, card), Zone::Hand);
    assert!(named(&state, P0, MUTAGEN).is_empty());
    assert!(state.objects.get(ooze).tapped);
}

// ---- The Ooze: simultaneous departures -------------------------------------------------

/// 603.10a: The Ooze's leave trigger looks back in time, so it triggers for a
/// creature with +1/+1 counters that leaves at the same time as The Ooze.
/// Pinnacle Starcage (Azorius Control, a top-10 deck) exiles every artifact
/// and creature with mana value 2 or less at once, The Ooze (mana value 2)
/// included.
#[test]
fn the_ooze_counts_creatures_exiled_with_it_by_pinnacle_starcage() {
    let mut state = plains();
    let ooze = put(&mut state, P0, OOZE, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    state.objects.get_mut(elves).counters.plus1_plus1 = 2;
    let wolf = put(&mut state, P0, WOLF, Zone::Battlefield);
    state.objects.get_mut(wolf).counters.plus1_plus1 = 1;
    let cage = put(&mut state, P0, "Pinnacle Starcage", Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W, ManaColor::W], 1);
    cast(&mut state, cage);
    settled(&mut state);
    assert_eq!(zone(&state, ooze), Zone::Exile);
    assert_eq!(zone(&state, elves), Zone::Exile);
    assert_eq!(
        named(&state, P0, MUTAGEN).len(),
        3,
        "2 for the Elves, 1 for the Wolf"
    );
}

/// The same simultaneous departure, committed directly with The Ooze moved
/// first in the batch.
#[test]
fn the_ooze_moved_first_in_a_simultaneous_batch_still_triggers() {
    let mut state = plains();
    let ooze = put(&mut state, P0, OOZE, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    state.objects.get_mut(elves).counters.plus1_plus1 = 2;
    event::propose_and_commit_batch(
        &mut state,
        vec![
            ProposedEvent::zone_change(ooze, Zone::Graveyard),
            ProposedEvent::zone_change(elves, Zone::Graveyard),
        ],
    );
    settled(&mut state);
    assert_eq!(zone(&state, ooze), Zone::Graveyard);
    assert_eq!(named(&state, P0, MUTAGEN).len(), 2);
}

/// The Ooze moved after the creature in the same batch.
#[test]
fn the_ooze_moved_after_the_creature_in_a_simultaneous_batch_triggers() {
    let mut state = plains();
    let ooze = put(&mut state, P0, OOZE, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    state.objects.get_mut(elves).counters.plus1_plus1 = 2;
    event::propose_and_commit_batch(
        &mut state,
        vec![
            ProposedEvent::zone_change(elves, Zone::Graveyard),
            ProposedEvent::zone_change(ooze, Zone::Graveyard),
        ],
    );
    settled(&mut state);
    assert_eq!(zone(&state, ooze), Zone::Graveyard);
    assert_eq!(named(&state, P0, MUTAGEN).len(), 2);
}

/// Permanents sacrificed together to pay one cost leave at the same time:
/// Salvage Titan's alternative cost sacrifices three artifacts as one group.
/// The Ooze, sacrificed first, still sees the artifact creature with +1/+1
/// counters sacrificed with it.
#[test]
fn the_ooze_sacrificed_for_one_cost_with_a_creature_still_triggers() {
    let mut state = plains();
    let ooze = put(&mut state, P0, OOZE, Zone::Battlefield);
    let ballista = put(&mut state, P0, "Walking Ballista", Zone::Battlefield);
    state.objects.get_mut(ballista).counters.plus1_plus1 = 2;
    let jar = put(&mut state, P0, "Welding Jar", Zone::Battlefield);
    let titan = put(&mut state, P0, "Salvage Titan", Zone::Hand);
    cast(&mut state, titan);
    // The Ooze is chosen first; the last artifact is the only one left to
    // choose.
    let mut order = vec![ooze, ballista, jar].into_iter();
    for _ in 0..10 {
        match next(&mut state) {
            Decision::ChooseCastMode { options, .. } => {
                assert!(options.contains(&engine::CastMode::Alternative));
                act(
                    &mut state,
                    Action::ChooseCastMode(engine::CastMode::Alternative),
                );
            }
            Decision::ChooseCostTargets { candidates, .. } => {
                let object = order.next().expect("three artifacts");
                assert!(candidates.contains(&object), "{object:?} in {candidates:?}");
                act(&mut state, Action::ChooseCostTarget(object));
            }
            _ => break,
        }
    }
    assert_eq!(
        order.next(),
        Some(jar),
        "the Ooze and the Ballista were chosen"
    );
    settled(&mut state);
    for object in [ooze, ballista, jar] {
        assert_eq!(zone(&state, object), Zone::Graveyard);
    }
    assert_eq!(zone(&state, titan), Zone::Battlefield);
    assert_eq!(named(&state, P0, MUTAGEN).len(), 2);
}

/// A creature token with counters that dies to a state-based action (and
/// then ceases to exist) still makes Mutagens.
#[test]
fn the_ooze_counts_a_token_creature_killed_by_state_based_actions() {
    let mut state = plains();
    put(&mut state, P0, OOZE, Zone::Battlefield);
    let wolf = put(&mut state, P0, WOLF, Zone::Battlefield);
    state.objects.get_mut(wolf).counters.plus1_plus1 = 2;
    state.objects.get_mut(wolf).damage = 4;
    // State-based actions are checked as a player would receive priority.
    pass_until(&mut state, |s| s.step == Step::BeginCombat);
    // Resolve the trigger if it was put on the stack as combat began.
    settled(&mut state);
    assert_ne!(zone(&state, wolf), Zone::Battlefield);
    assert_eq!(named(&state, P0, MUTAGEN).len(), 2);
}

/// Starcage's batch also exiles an opponent's creature with counters: The
/// Ooze sees only creatures its controller controlled.
#[test]
fn the_ooze_ignores_an_opponents_creature_exiled_in_the_same_batch() {
    let mut state = plains();
    let ooze = put(&mut state, P0, OOZE, Zone::Battlefield);
    let mine = put(&mut state, P0, ELVES, Zone::Battlefield);
    state.objects.get_mut(mine).counters.plus1_plus1 = 1;
    let theirs = put(&mut state, P1, ELVES, Zone::Battlefield);
    state.objects.get_mut(theirs).counters.plus1_plus1 = 3;
    let cage = put(&mut state, P0, "Pinnacle Starcage", Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W, ManaColor::W], 1);
    cast(&mut state, cage);
    settled(&mut state);
    for object in [ooze, mine, theirs] {
        assert_eq!(zone(&state, object), Zone::Exile);
    }
    assert_eq!(named(&state, P0, MUTAGEN).len(), 1);
    assert!(named(&state, P1, MUTAGEN).is_empty());
}

/// Only a departure in The Ooze's own batch is seen after it left. Here the
/// first Ooze leaves with the Elves; a second Ooze arrives; then the
/// Mongrel leaves in a later batch, before any trigger is put on the
/// stack. The second Ooze sees the Mongrel; the first sees only the Elves.
#[test]
fn the_ooze_does_not_see_a_creature_that_leaves_in_a_later_batch() {
    let mut state = plains();
    let first = put(&mut state, P0, OOZE, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    state.objects.get_mut(elves).counters.plus1_plus1 = 2;
    let mongrel = put(&mut state, P0, MONGREL, Zone::Battlefield);
    state.objects.get_mut(mongrel).counters.plus1_plus1 = 3;
    let second = put(&mut state, P0, OOZE, Zone::Graveyard);
    event::propose_and_commit_batch(
        &mut state,
        vec![
            ProposedEvent::zone_change(first, Zone::Graveyard),
            ProposedEvent::zone_change(elves, Zone::Graveyard),
        ],
    );
    move_to(&mut state, second, Zone::Battlefield);
    event::propose_and_commit_batch(
        &mut state,
        vec![ProposedEvent::zone_change(mongrel, Zone::Graveyard)],
    );
    settled(&mut state);
    assert_eq!(zone(&state, mongrel), Zone::Graveyard);
    assert_eq!(
        named(&state, P0, MUTAGEN).len(),
        5,
        "2 for the Elves (first Ooze), 3 for the Mongrel (second Ooze)"
    );
}

// ---- Michelangelo with a doubler ------------------------------------------------------

/// Innkeeper's Talent at level 3 for P0 ("If you would put one or more
/// counters on a permanent or player, put twice that many of each of those
/// kinds of counters on that permanent or player instead"), levelled
/// through its own abilities.
fn innkeepers_talent_at_level_three(state: &mut GameState) {
    let class = put(state, P0, "Innkeeper's Talent", Zone::Battlefield);
    pool(state, P0, &[ManaColor::G], 0);
    act(state, Action::ActivateAbility(class, 0));
    settled(state);
    pool(state, P0, &[ManaColor::G], 3);
    act(state, Action::ActivateAbility(class, 1));
    settled(state);
}

/// Plays on until the stack is empty, answering an X choice with `x`;
/// whether the game halted on the way.
fn halted(state: &mut GameState, x: u16) -> bool {
    for _ in 0..50 {
        match engine::advance_until_decision(state) {
            Decision::Halted { .. } => return true,
            Decision::OrderTriggers { pending, .. } => {
                let order = (0..pending.len()).collect();
                engine::step(state, Action::OrderTriggers(order)).unwrap();
            }
            Decision::CastSpellOrPass { .. }
                if state.stack.is_empty() && state.engine.pending_triggers.is_empty() =>
            {
                return false
            }
            Decision::CastSpellOrPass { .. } => engine::step(state, Action::Pass).unwrap(),
            Decision::ChooseEffectOption { option_count, .. } if option_count > 2 => {
                engine::step(state, Action::ChooseEffectOption(x)).unwrap()
            }
            other => panic!("unexpected decision {other:?}"),
        }
    }
    panic!("did not settle");
}

/// 616.1: with a doubler, the creature's controller would choose whether
/// Michelangelo's "plus one" applies before or after the doubling. The
/// engine offers no such choice for counters, so each kind of placement
/// halts the game rather than pick an order.
#[test]
fn michelangelo_with_a_doubler_halts_instead_of_choosing_an_order() {
    // Without Michelangelo, the doubler alone applies.
    let mut state = plains();
    innkeepers_talent_at_level_three(&mut state);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mutagen = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    pool(&mut state, P0, &[], 1);
    activate_mutagen(&mut state, mutagen, elves);
    settled(&mut state);
    assert_eq!(counters(&state, elves), 2);

    // A Mutagen's counter (an effect's counters on its target).
    let mut state = plains();
    innkeepers_talent_at_level_three(&mut state);
    put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mutagen = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    pool(&mut state, P0, &[], 1);
    activate_mutagen(&mut state, mutagen, elves);
    assert!(halted(&mut state, 0));
    assert_eq!(counters(&state, elves), 0);

    // Practiced Offense (a counter on each creature).
    let mut state = plains();
    innkeepers_talent_at_level_three(&mut state);
    put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    let mongrel = put(&mut state, P0, MONGREL, Zone::Battlefield);
    let offense = put(&mut state, P0, OFFENSE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 2);
    cast_offense(&mut state, offense, P0, mongrel);
    assert!(halted(&mut state, 0));
    assert_eq!(counters(&state, mongrel), 0);

    // Guiding Hydra entering with X counters.
    let mut state = plains();
    innkeepers_talent_at_level_three(&mut state);
    put(&mut state, P0, MICHELANGELO, Zone::Battlefield);
    let hydra = put(&mut state, P0, HYDRA, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 2);
    cast(&mut state, hydra);
    assert!(halted(&mut state, 2));

    // An opponent's Michelangelo doesn't apply to P0's creature.
    let mut state = plains();
    innkeepers_talent_at_level_three(&mut state);
    put(&mut state, P1, MICHELANGELO, Zone::Battlefield);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mutagen = put(&mut state, P0, MUTAGEN, Zone::Battlefield);
    pool(&mut state, P0, &[], 1);
    activate_mutagen(&mut state, mutagen, elves);
    settled(&mut state);
    assert_eq!(counters(&state, elves), 2);
}

// ---- Phased-out creatures -------------------------------------------------------------

/// P0 activates Talon Gates of Madara from hand ({4}: put it onto the
/// battlefield) at its priority; its entry trigger phases `target` out.
/// Returns once `target` phased out, whatever else is on the stack.
fn phase_out(state: &mut GameState, target: ObjectId) {
    let gates = put(state, P0, "Talon Gates of Madara", Zone::Hand);
    pool(state, P0, &[], 4);
    act(state, Action::ActivateAbility(gates, 0));
    for _ in 0..60 {
        if mtg_kernel::state::object_is_phased_out(state, target) {
            return;
        }
        match next(state) {
            Decision::ChooseTargets { legal_targets, .. } => {
                assert!(legal_targets.contains(&Target::Object(target)));
                act(state, Action::ChooseTarget(Target::Object(target)));
            }
            Decision::OrderTriggers { pending, .. } => {
                act(state, Action::OrderTriggers((0..pending.len()).collect()))
            }
            Decision::CastSpellOrPass { .. } => act(state, Action::Pass),
            other => panic!("unexpected decision {other:?}"),
        }
    }
    panic!("the target never phased out");
}

/// 702.26b: a phased-out creature is treated as though it doesn't exist, so
/// "each creature target player controls" and "each other creature you
/// control" skip it. Here it phases out while each ability waits.
#[test]
fn counters_on_each_creature_skip_a_phased_out_creature() {
    let mut state = plains();
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mongrel = put(&mut state, P0, MONGREL, Zone::Battlefield);
    let offense = put(&mut state, P0, OFFENSE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 2);
    cast_offense(&mut state, offense, P0, mongrel);
    phase_out(&mut state, elves);
    assert_eq!(zone(&state, offense), Zone::Stack);
    resolve_offense(&mut state, 0);
    assert_eq!(counters(&state, mongrel), 1);
    assert_eq!(counters(&state, elves), 0);
    assert!(mtg_kernel::state::object_is_phased_out(&state, elves));

    let mut state = plains();
    let hydra = put(&mut state, P0, HYDRA, Zone::Battlefield);
    state.objects.get_mut(hydra).counters.plus1_plus1 = 2;
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    let mongrel = put(&mut state, P0, MONGREL, Zone::Battlefield);
    pass_until(&mut state, |s| {
        s.step == Step::BeginCombat && !s.stack.is_empty() && s.priority_player == P0
    });
    phase_out(&mut state, elves);
    hydra_choice(&mut state).expect("the Hydra's trigger");
    act(
        &mut state,
        Action::ChooseEffectTarget(Target::Object(hydra)),
    );
    settled(&mut state);
    assert_eq!(counters(&state, hydra), 1);
    assert_eq!(counters(&state, mongrel), 1);
    assert_eq!(counters(&state, elves), 0);
}
