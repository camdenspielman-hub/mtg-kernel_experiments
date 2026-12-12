//! Rules tests for the December 2026 Standard top-10 lane w11:
//! Mono-Green Landfall (and the shared Meltstrider's Resolve).
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::{
    card_id_by_name, AltCostCondition, CardCapability, Keywords, CARD_DEFS,
};
use mtg_kernel::engine::{self, Action, CastMode, Decision};
use mtg_kernel::event::{self, ProposedEvent};
use mtg_kernel::ids::{ObjectId, PlayerId};
use mtg_kernel::mana::ManaColor;
use mtg_kernel::state::{GameObject, GameState, ObjectStateV4, Step, Target, Zone};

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

const P0: PlayerId = PlayerId::P0;
const P1: PlayerId = PlayerId::P1;

const HYDRA: &str = "Mossborn Hydra";
const CHOCOBO: &str = "Sazh's Chocobo";
const HARMONIZER: &str = "Mightform Harmonizer";
const FIELD: &str = "Demolition Field";

#[test]
fn w11_cards_are_registered() {
    for name in CARDS {
        assert!(card_id_by_name(name).is_some(), "{name}");
    }
}

// ---------------------------------------------------------------------------
// Harness
// ---------------------------------------------------------------------------

fn id(name: &str) -> u16 {
    card_id_by_name(name).unwrap_or_else(|| panic!("{name}"))
}

fn game(library: &[&str]) -> GameState {
    let ids: Vec<u16> = library.iter().map(|name| id(name)).collect();
    let mut state = GameState::new_from_libraries(
        &ids,
        &ids,
        |id| CARD_DEFS[id as usize].object_name.into(),
        0x5046_0000_0000 + 0x3311,
    );
    state.active_player = P0;
    state.priority_player = P0;
    state.step = Step::Main1;
    state
}

fn forests() -> GameState {
    game(&["Forest"; 20])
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
/// incarnation and entry triggers).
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

fn power_toughness(state: &GameState, object: ObjectId) -> (i32, i32) {
    (
        engine::effective_power(state, object),
        engine::effective_toughness(state, object),
    )
}

fn plus_one_counters(state: &GameState, object: ObjectId) -> i32 {
    state.objects.get(object).counters.plus1_plus1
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

/// Settles, answering every choice with `answer`.
fn settle_with(state: &mut GameState, mut answer: impl FnMut(&GameState, Decision) -> Action) {
    while let Some(decision) = settle(state) {
        let action = answer(state, decision);
        act(state, action);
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

fn activatable(state: &mut GameState, source: ObjectId, index: u8) -> bool {
    priority(state).1.contains(&(source, index))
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

/// Activates ability `index` of `source`, answering its target prompts,
/// and stops with the ability on the stack.
fn activate(state: &mut GameState, source: ObjectId, index: u8, targets: &[Target]) {
    assert!(
        activatable(state, source, index),
        "{} ability {index} not activatable",
        state.objects.get(source).name
    );
    act(state, Action::ActivateAbility(source, index));
    for target in targets {
        choose_target(state, *target);
    }
    // The driver pays the costs on the next advance. Stop before resolution.
    priority(state);
    assert_eq!(state.stack.last().map(|row| row.source), Some(source));
}

/// The legal targets the first target prompt of activating ability `index`
/// of `source` offers; the activation is then abandoned.
fn activation_targets(state: &GameState, source: ObjectId, index: u8) -> Vec<Target> {
    let mut probe = state.clone();
    assert!(activatable(&mut probe, source, index));
    act(&mut probe, Action::ActivateAbility(source, index));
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

/// Puts `count` lands named `name` from `player`'s hand onto the
/// battlefield in one simultaneous event batch.
fn lands_enter_together(state: &mut GameState, player: PlayerId, name: &str, count: usize) {
    let lands: Vec<ObjectId> = (0..count)
        .map(|_| put(state, player, name, Zone::Hand))
        .collect();
    event::propose_and_commit_batch(
        state,
        lands
            .iter()
            .map(|&land| ProposedEvent::zone_change(land, Zone::Battlefield))
            .collect(),
    );
    for land in lands {
        assert_eq!(zone(state, land), Zone::Battlefield);
    }
}

fn run_until(
    state: &mut GameState,
    stop: impl Fn(&GameState) -> bool,
    mut answer: impl FnMut(&GameState, &Decision) -> Option<Action>,
) {
    for _ in 0..3000 {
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
            Decision::Discard { count, choices, .. } => {
                Action::Discard(choices.into_iter().take(count as usize).collect())
            }
            other => panic!("unexpected decision: {other:?}"),
        };
        act(state, action);
    }
    panic!("did not reach target state");
}

/// Plays on to the first main phase of the next turn.
fn to_next_turn(state: &mut GameState) {
    let turn = state.turn;
    let active = state.active_player;
    run_until(
        state,
        |s| (s.turn != turn || s.active_player != active) && s.step == Step::Main1,
        |_, _| None,
    );
}

fn battlefield_named(state: &GameState, player: PlayerId, name: &str) -> Vec<ObjectId> {
    state.players[player.index()]
        .battlefield
        .iter()
        .copied()
        .filter(|&object| state.objects.get(object).card_def == id(name))
        .collect()
}

#[test]
fn w11_batch_one_definitions_are_full() {
    for name in [HYDRA, CHOCOBO, HARMONIZER, FIELD] {
        let def = &CARD_DEFS[id(name) as usize];
        assert_eq!(def.capability, CardCapability::Full, "{name}");
    }
    let hydra = &CARD_DEFS[id(HYDRA) as usize];
    assert_eq!(
        hydra.enters_with_plus_one_counters.map(|entry| entry.count),
        Some(1)
    );
    assert_ne!(hydra.keywords.0 & Keywords::TRAMPLE.0, 0);
    let harmonizer = &CARD_DEFS[id(HARMONIZER) as usize];
    assert_eq!(
        harmonizer.alt_cost.map(|alt| alt.condition),
        Some(AltCostCondition::WarpFromHand)
    );
    let field = &CARD_DEFS[id(FIELD) as usize];
    assert_eq!(field.activated_abilities.len(), 1);
    assert!(!field.enters_battlefield_tapped);
}

// ---------------------------------------------------------------------------
// Mossborn Hydra
// ---------------------------------------------------------------------------

#[test]
fn mossborn_hydra_is_cast_with_a_counter_and_trample() {
    let mut state = forests();
    let hydra = put(&mut state, P0, HYDRA, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 2);
    cast(&mut state, hydra, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, hydra), Zone::Battlefield);
    assert_eq!(plus_one_counters(&state, hydra), 1);
    assert_eq!(power_toughness(&state, hydra), (1, 1));
    assert!(engine::has_effective_keyword(
        &state,
        hydra,
        Keywords::TRAMPLE
    ));
}

#[test]
fn mossborn_hydra_landfall_doubles_its_counters_for_each_own_land() {
    let mut state = forests();
    let hydra = put(&mut state, P0, HYDRA, Zone::Hand);
    move_to(&mut state, hydra, Zone::Battlefield);
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, hydra), 1);
    // An opponent's land does not trigger it.
    lands_enter_together(&mut state, P1, "Forest", 1);
    priority(&mut state);
    assert!(state.stack.is_empty());
    assert_eq!(plus_one_counters(&state, hydra), 1);
    play(&mut state, "Forest");
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, hydra), 2);
    // Two lands entering together trigger twice: 2 -> 4 -> 8.
    lands_enter_together(&mut state, P0, "Forest", 2);
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, hydra), 8);
    assert_eq!(power_toughness(&state, hydra), (8, 8));
}

// ---------------------------------------------------------------------------
// Sazh's Chocobo
// ---------------------------------------------------------------------------

#[test]
fn sazhs_chocobo_landfall_puts_a_counter_on_itself() {
    let mut state = forests();
    let chocobo = put(&mut state, P0, CHOCOBO, Zone::Battlefield);
    assert_eq!(power_toughness(&state, chocobo), (0, 1));
    play(&mut state, "Forest");
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, chocobo), 1);
    assert_eq!(power_toughness(&state, chocobo), (1, 2));
    // An opponent's land does not trigger it.
    lands_enter_together(&mut state, P1, "Forest", 1);
    priority(&mut state);
    assert!(state.stack.is_empty());
    assert_eq!(plus_one_counters(&state, chocobo), 1);
}

#[test]
fn sazhs_chocobo_triggers_once_per_land_entering_together() {
    let mut state = forests();
    let chocobo = put(&mut state, P0, CHOCOBO, Zone::Battlefield);
    lands_enter_together(&mut state, P0, "Forest", 2);
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, chocobo), 2);
    assert_eq!(power_toughness(&state, chocobo), (2, 3));
}

#[test]
fn sazhs_chocobo_trigger_does_not_reach_a_new_incarnation() {
    let mut state = forests();
    let chocobo = put(&mut state, P0, CHOCOBO, Zone::Battlefield);
    play(&mut state, "Forest");
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    // It leaves and returns: a new object the trigger no longer refers to.
    move_to(&mut state, chocobo, Zone::Hand);
    move_to(&mut state, chocobo, Zone::Battlefield);
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, chocobo), 0);
    assert_eq!(power_toughness(&state, chocobo), (0, 1));
}

// ---------------------------------------------------------------------------
// Mightform Harmonizer
// ---------------------------------------------------------------------------

#[test]
fn mightform_harmonizer_landfall_doubles_target_controlled_creatures_power_until_end_of_turn() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    play(&mut state, "Forest");
    // Only creatures its controller controls are legal targets.
    match next(&mut state) {
        Decision::ChooseTargets { legal_targets, .. } => {
            assert!(legal_targets.contains(&Target::Object(harmonizer)));
            assert!(legal_targets.contains(&Target::Object(elves)));
            assert!(!legal_targets.contains(&Target::Object(enemy)));
        }
        other => panic!("expected targets, got {other:?}"),
    }
    act(&mut state, Action::ChooseTarget(Target::Object(harmonizer)));
    settled(&mut state);
    assert_eq!(power_toughness(&state, harmonizer), (8, 4));
    assert_eq!(power_toughness(&state, elves), (1, 1));
    to_next_turn(&mut state);
    assert_eq!(power_toughness(&state, harmonizer), (4, 4));
}

#[test]
fn mightform_harmonizer_doubles_the_power_its_target_has_as_each_trigger_resolves() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    lands_enter_together(&mut state, P0, "Forest", 2);
    let mut targeted = 0;
    settle_with(&mut state, |_, decision| match decision {
        Decision::ChooseTargets { legal_targets, .. } => {
            assert!(legal_targets.contains(&Target::Object(harmonizer)));
            targeted += 1;
            Action::ChooseTarget(Target::Object(harmonizer))
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_eq!(targeted, 2);
    // 4 -> 8 -> 16: the second doubling reads the already doubled power.
    assert_eq!(power_toughness(&state, harmonizer), (16, 4));
}

#[test]
fn mightform_harmonizer_ignores_opponents_lands_and_a_departed_target() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    lands_enter_together(&mut state, P1, "Forest", 1);
    priority(&mut state);
    assert!(state.stack.is_empty());
    play(&mut state, "Forest");
    choose_target(&mut state, Target::Object(elves));
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    // The target leaves and returns: a new object, so the trigger does
    // nothing.
    move_to(&mut state, elves, Zone::Hand);
    move_to(&mut state, elves, Zone::Battlefield);
    settled(&mut state);
    assert_eq!(power_toughness(&state, elves), (1, 1));
    assert_eq!(power_toughness(&state, harmonizer), (4, 4));
}

#[test]
fn mightform_harmonizer_warps_then_is_cast_normally_from_exile_on_a_later_turn() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Hand);
    // {2}{G} pays only the warp cost.
    pool(&mut state, P0, &[ManaColor::G], 2);
    cast(&mut state, harmonizer, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, harmonizer), Zone::Battlefield);
    assert!(state.objects.get(harmonizer).v4.warped_v1);
    // Its landfall works while it is warped in.
    let forest = play(&mut state, "Forest");
    choose_target(&mut state, Target::Object(harmonizer));
    settled(&mut state);
    assert_eq!(power_toughness(&state, harmonizer), (8, 4));
    // Exiled at the beginning of the next end step.
    to_next_turn(&mut state);
    assert_eq!(zone(&state, harmonizer), Zone::Exile);
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P0);
    // From exile only the mana cost may be paid: warp is from the hand.
    state.objects.get_mut(forest).tapped = true;
    pool(&mut state, P0, &[ManaColor::G], 2);
    assert!(!castable(&mut state, harmonizer));
    pool(&mut state, P0, &[ManaColor::G], 0);
    cast(&mut state, harmonizer, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, harmonizer), Zone::Battlefield);
    assert!(!state.objects.get(harmonizer).v4.warped_v1);
    to_next_turn(&mut state);
    assert_eq!(zone(&state, harmonizer), Zone::Battlefield);
}

#[test]
fn mightform_harmonizer_cast_for_its_mana_cost_stays() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G, ManaColor::G], 2);
    assert!(castable(&mut state, harmonizer));
    act(&mut state, Action::CastSpell(harmonizer));
    match next(&mut state) {
        Decision::ChooseCastMode { options, .. } => {
            assert!(options.contains(&CastMode::Normal));
            assert!(options.contains(&CastMode::Alternative));
        }
        other => panic!("expected the warp choice, got {other:?}"),
    }
    act(&mut state, Action::ChooseCastMode(CastMode::Normal));
    settled(&mut state);
    assert_eq!(zone(&state, harmonizer), Zone::Battlefield);
    assert!(!state.objects.get(harmonizer).v4.warped_v1);
    assert_eq!(mana(&state, P0, ManaColor::G), 0);
    to_next_turn(&mut state);
    assert_eq!(zone(&state, harmonizer), Zone::Battlefield);
}

#[test]
fn mightform_harmonizer_warp_chosen_over_its_mana_cost_exiles_it() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G, ManaColor::G], 2);
    act(&mut state, Action::CastSpell(harmonizer));
    assert!(matches!(next(&mut state), Decision::ChooseCastMode { .. }));
    act(&mut state, Action::ChooseCastMode(CastMode::Alternative));
    settled(&mut state);
    assert_eq!(zone(&state, harmonizer), Zone::Battlefield);
    assert!(state.objects.get(harmonizer).v4.warped_v1);
    to_next_turn(&mut state);
    assert_eq!(zone(&state, harmonizer), Zone::Exile);
}

// ---------------------------------------------------------------------------
// Demolition Field
// ---------------------------------------------------------------------------

#[test]
fn demolition_field_taps_for_colorless() {
    let mut state = plains();
    let field = put(&mut state, P0, FIELD, Zone::Hand);
    act(&mut state, Action::PlayLand(field));
    settled(&mut state);
    assert!(!state.objects.get(field).tapped);
    act(&mut state, Action::ActivateManaAbility(field));
    assert_eq!(mana(&state, P0, ManaColor::C), 1);
    assert!(state.objects.get(field).tapped);
}

#[test]
fn demolition_field_costs_two_and_targets_only_an_opponents_nonbasic_land() {
    let mut state = plains();
    let field = put(&mut state, P0, FIELD, Zone::Battlefield);
    let crypt = put(&mut state, P1, "Blood Crypt", Zone::Battlefield);
    let mountain = put(&mut state, P1, "Mountain", Zone::Battlefield);
    let own = put(&mut state, P0, "Blood Crypt", Zone::Battlefield);
    // Its own mana can't pay for an ability that taps it; one other land
    // is not enough.
    assert!(!activatable(&mut state, field, 0));
    pool(&mut state, P0, &[], 2);
    let targets = activation_targets(&state, field, 0);
    assert_eq!(targets, vec![Target::Object(crypt)]);
    assert!(!targets.contains(&Target::Object(mountain)));
    assert!(!targets.contains(&Target::Object(own)));
}

#[test]
fn demolition_field_destroys_the_land_then_each_player_may_fetch_a_basic() {
    let mut state = plains();
    let field = put(&mut state, P0, FIELD, Zone::Battlefield);
    let crypt = put(&mut state, P1, "Blood Crypt", Zone::Battlefield);
    pool(&mut state, P0, &[], 2);
    activate(&mut state, field, 0, &[Target::Object(crypt)]);
    // Sacrificed as a cost.
    assert_eq!(zone(&state, field), Zone::Graveyard);
    assert_eq!(mana(&state, P0, ManaColor::C), 0);
    let mut askers = Vec::new();
    let mut searchers = Vec::new();
    settle_with(&mut state, |state, decision| match decision {
        Decision::ChooseEffectOption {
            player,
            option_count,
            ..
        } => {
            assert_eq!(option_count, 2);
            // The land is already destroyed when its controller chooses.
            assert_eq!(zone(state, crypt), Zone::Graveyard);
            askers.push(player);
            Action::ChooseEffectOption(1)
        }
        Decision::ChooseEffectTargets {
            player,
            legal_targets,
            ..
        } => {
            searchers.push(player);
            Action::ChooseEffectTarget(legal_targets[0])
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    // That land's controller first, then the ability's controller.
    assert_eq!(askers, vec![P1, P0]);
    assert_eq!(searchers, vec![P1, P0]);
    assert_eq!(zone(&state, crypt), Zone::Graveyard);
    for player in [P0, P1] {
        let fetched = battlefield_named(&state, player, "Plains");
        assert_eq!(fetched.len(), 1, "{player:?}");
        // Onto the battlefield untapped, under the searcher's control.
        assert!(!state.objects.get(fetched[0]).tapped);
        assert_eq!(state.objects.get(fetched[0]).controller, player);
        assert_eq!(state.players[player.index()].library.len(), 19);
    }
}

#[test]
fn demolition_field_searches_are_optional_and_shuffle_only_when_taken() {
    // P1 declines (no shuffle); P0 searches.
    let mut state = plains();
    let field = put(&mut state, P0, FIELD, Zone::Battlefield);
    let crypt = put(&mut state, P1, "Blood Crypt", Zone::Battlefield);
    pool(&mut state, P0, &[], 2);
    let before = state.players[P1.index()].library.clone();
    activate(&mut state, field, 0, &[Target::Object(crypt)]);
    settle_with(&mut state, |_, decision| match decision {
        Decision::ChooseEffectOption { player, .. } => {
            Action::ChooseEffectOption(u16::from(player == P0))
        }
        Decision::ChooseEffectTargets {
            player,
            legal_targets,
            ..
        } => {
            assert_eq!(player, P0);
            Action::ChooseEffectTarget(legal_targets[0])
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_eq!(zone(&state, crypt), Zone::Graveyard);
    assert_eq!(state.players[P1.index()].library, before);
    assert!(battlefield_named(&state, P1, "Plains").is_empty());
    assert_eq!(battlefield_named(&state, P0, "Plains").len(), 1);

    // Both decline: no land, no shuffle.
    let mut state = plains();
    let field = put(&mut state, P0, FIELD, Zone::Battlefield);
    let crypt = put(&mut state, P1, "Blood Crypt", Zone::Battlefield);
    pool(&mut state, P0, &[], 2);
    let libraries = [
        state.players[0].library.clone(),
        state.players[1].library.clone(),
    ];
    activate(&mut state, field, 0, &[Target::Object(crypt)]);
    let mut asked = 0;
    settle_with(&mut state, |_, decision| match decision {
        Decision::ChooseEffectOption { .. } => {
            asked += 1;
            Action::ChooseEffectOption(0)
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_eq!(asked, 2);
    assert_eq!(zone(&state, crypt), Zone::Graveyard);
    assert_eq!(state.players[0].library, libraries[0]);
    assert_eq!(state.players[1].library, libraries[1]);
    assert!(battlefield_named(&state, P0, "Plains").is_empty());
    assert!(battlefield_named(&state, P1, "Plains").is_empty());
}

#[test]
fn demolition_field_searches_even_when_the_land_survives() {
    let mut state = plains();
    let field = put(&mut state, P0, FIELD, Zone::Battlefield);
    let bridge = put(&mut state, P1, "Rustvale Bridge", Zone::Battlefield);
    pool(&mut state, P0, &[], 2);
    activate(&mut state, field, 0, &[Target::Object(bridge)]);
    let mut askers = Vec::new();
    settle_with(&mut state, |_, decision| match decision {
        Decision::ChooseEffectOption { player, .. } => {
            askers.push(player);
            Action::ChooseEffectOption(1)
        }
        Decision::ChooseEffectTargets { legal_targets, .. } => {
            Action::ChooseEffectTarget(legal_targets[0])
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    // Indestructible: it stays, and both players still may search.
    assert_eq!(zone(&state, bridge), Zone::Battlefield);
    assert_eq!(askers, vec![P1, P0]);
    assert_eq!(battlefield_named(&state, P0, "Plains").len(), 1);
    assert_eq!(battlefield_named(&state, P1, "Plains").len(), 1);
}

#[test]
fn demolition_field_does_nothing_when_its_target_is_gone() {
    let mut state = plains();
    let field = put(&mut state, P0, FIELD, Zone::Battlefield);
    let crypt = put(&mut state, P1, "Blood Crypt", Zone::Battlefield);
    pool(&mut state, P0, &[], 2);
    let libraries = [
        state.players[0].library.clone(),
        state.players[1].library.clone(),
    ];
    activate(&mut state, field, 0, &[Target::Object(crypt)]);
    move_to(&mut state, crypt, Zone::Hand);
    // No player is offered a search.
    settled(&mut state);
    assert!(state.stack.is_empty());
    assert_eq!(zone(&state, field), Zone::Graveyard);
    assert_eq!(zone(&state, crypt), Zone::Hand);
    assert_eq!(state.players[0].library, libraries[0]);
    assert_eq!(state.players[1].library, libraries[1]);
}
