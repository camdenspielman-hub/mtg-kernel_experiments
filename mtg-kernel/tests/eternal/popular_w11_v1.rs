//! Rules tests for the December 2026 Standard top-10 lane w11:
//! Mono-Green Landfall (and the shared Meltstrider's Resolve).
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::{
    card_id_by_name, AltCostCondition, AttachmentDef, AuraCreatureStaticDef, CardCapability,
    CardDef, CardType, DynamicCountDef, EntersTappedUnlessControllerDef, GenericCostReductionDef,
    Keywords, Subtype, Supertype, TargetSpec, CARD_DEFS,
};
use mtg_kernel::engine::{self, Action, CastMode, Decision};
use mtg_kernel::event::{self, ProposedEvent};
use mtg_kernel::ids::{ObjectId, PlayerId};
use mtg_kernel::mana::ManaColor;
use mtg_kernel::popular_counters_v1::{counter_count, CounterV1};
use mtg_kernel::rl::legal_action_candidates_v1;
use mtg_kernel::state::{GameObject, GameState, ObjectStateV4, Step, Target, Zone};
use mtg_kernel::surface_v2::{HarnessSurfaceV2, SurfaceAction, SurfaceDecision};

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
const BA_SING_SE: &str = "Ba Sing Se";
const ASCENSION: &str = "Earthbender Ascension";
const PASSAGE: &str = "Elven Passage";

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

// ---------------------------------------------------------------------------
// Batch 2 helpers
// ---------------------------------------------------------------------------

fn is_creature(state: &GameState, object: ObjectId) -> bool {
    engine::object_has_type(state, object, CardType::Creature)
}

fn is_land(state: &GameState, object: ObjectId) -> bool {
    engine::object_has_type(state, object, CardType::Land)
}

fn has(state: &GameState, object: ObjectId, keyword: Keywords) -> bool {
    engine::has_effective_keyword(state, object, keyword)
}

fn quests(state: &GameState, object: ObjectId) -> i32 {
    counter_count(state, object, CounterV1::Quest)
}

fn life(state: &GameState, player: PlayerId) -> i32 {
    state.players[player.index()].life
}

fn library_len(state: &GameState, player: PlayerId) -> usize {
    state.players[player.index()].library.len()
}

/// P1 casts `spell` at `target` and everything resolves.
fn opponent_casts(state: &mut GameState, spell: &str, color: ManaColor, target: ObjectId) {
    let card = put(state, P1, spell, Zone::Hand);
    pool(state, P1, &[color], 0);
    state.priority_player = P1;
    cast(state, card, &[Target::Object(target)]);
    settled(state);
}

/// Activates Ba Sing Se's earthbend at `land`, paying {2}{G} from the pool,
/// and resolves it.
fn earthbend_with_ba_sing_se(state: &mut GameState, ba_sing_se: ObjectId, land: ObjectId) {
    pool(state, P0, &[ManaColor::G], 2);
    activate(state, ba_sing_se, 0, &[Target::Object(land)]);
    assert!(state.objects.get(ba_sing_se).tapped);
    settled(state);
}

/// Asserts `land` is an earthbent land with `counters` +1/+1 counters.
fn assert_earthbent(state: &GameState, land: ObjectId, counters: i32) {
    assert!(is_land(state, land));
    assert!(is_creature(state, land));
    assert!(has(state, land, Keywords::HASTE));
    assert_eq!(plus_one_counters(state, land), counters);
    assert_eq!(power_toughness(state, land), (counters, counters));
}

/// Asserts `land` is back on the battlefield tapped as a plain land.
fn assert_returned_tapped(state: &GameState, land: ObjectId) {
    assert_eq!(zone(state, land), Zone::Battlefield);
    assert!(state.objects.get(land).tapped, "returns tapped");
    assert!(is_land(state, land));
    assert!(!is_creature(state, land));
    assert!(!has(state, land, Keywords::HASTE));
    assert_eq!(plus_one_counters(state, land), 0);
}

#[test]
fn w11_batch_two_definitions_are_full() {
    for name in [BA_SING_SE, ASCENSION, PASSAGE] {
        let def = &CARD_DEFS[id(name) as usize];
        assert_eq!(def.capability, CardCapability::Full, "{name}");
    }
    let ba_sing_se = &CARD_DEFS[id(BA_SING_SE) as usize];
    assert_eq!(ba_sing_se.activated_abilities.len(), 1);
    assert!(ba_sing_se.activated_abilities[0].sorcery_speed_only);
    assert_eq!(
        ba_sing_se.enters_tapped_unless_controller,
        Some(EntersTappedUnlessControllerDef::ControlsBasicLandV1)
    );
    assert!(!ba_sing_se.enters_battlefield_tapped);
    let passage = &CARD_DEFS[id(PASSAGE) as usize];
    assert_eq!(passage.activated_abilities.len(), 1);
    assert!(!passage.activated_abilities[0].sorcery_speed_only);
    assert!(!passage.enters_battlefield_tapped);
}

// ---------------------------------------------------------------------------
// Ba Sing Se
// ---------------------------------------------------------------------------

#[test]
fn ba_sing_se_enters_tapped_unless_its_controller_controls_a_basic_land() {
    // (lands P0 controls, lands P1 controls, enters tapped)
    let cases: [(&[&str], &[&str], bool); 5] = [
        (&[], &[], true),
        (&["Forest"], &[], false),
        (&["Plains"], &[], false),
        (&[FIELD], &[], true),
        (&[], &["Forest"], true),
    ];
    for (own, theirs, tapped) in cases {
        let mut state = forests();
        for name in own {
            put(&mut state, P0, name, Zone::Battlefield);
        }
        for name in theirs {
            put(&mut state, P1, name, Zone::Battlefield);
        }
        let land = play(&mut state, BA_SING_SE);
        settled(&mut state);
        assert_eq!(
            state.objects.get(land).tapped,
            tapped,
            "own {own:?}, theirs {theirs:?}"
        );
    }
}

#[test]
fn ba_sing_se_taps_for_green() {
    let mut state = forests();
    put(&mut state, P0, "Forest", Zone::Battlefield);
    let land = play(&mut state, BA_SING_SE);
    settled(&mut state);
    act(&mut state, Action::ActivateManaAbility(land));
    assert_eq!(mana(&state, P0, ManaColor::G), 1);
    assert!(state.objects.get(land).tapped);
}

#[test]
fn ba_sing_se_earthbends_two_into_a_hasty_land_creature_it_controls() {
    let mut state = forests();
    let ba_sing_se = put(&mut state, P0, BA_SING_SE, Zone::Battlefield);
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    state.objects.get_mut(forest).summoning_sick = true;
    let enemy = put(&mut state, P1, "Forest", Zone::Battlefield);
    // Its own {G} can't pay for an ability that taps it.
    assert!(!activatable(&mut state, ba_sing_se, 0));
    pool(&mut state, P0, &[ManaColor::G], 2);
    // Target land you control: itself included, never an opponent's land.
    let targets = activation_targets(&state, ba_sing_se, 0);
    assert!(targets.contains(&Target::Object(forest)));
    assert!(targets.contains(&Target::Object(ba_sing_se)));
    assert!(!targets.contains(&Target::Object(enemy)));
    activate(&mut state, ba_sing_se, 0, &[Target::Object(forest)]);
    settled(&mut state);
    assert_earthbent(&state, forest, 2);
    assert!(!is_creature(&state, enemy));
    // Haste: it can attack the turn it became a creature.
    assert!(engine::has_effective_keyword(
        &state,
        forest,
        Keywords::HASTE
    ));
    // The animation is permanent.
    to_next_turn(&mut state);
    to_next_turn(&mut state);
    assert_earthbent(&state, forest, 2);
}

/// The earthbend helper Ba Sing Se and Earthbender Ascension share with
/// Badgermole Cub still earthbends 1 for the Cub.
#[test]
fn badgermole_cub_still_earthbends_one() {
    let mut state = forests();
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    let cub = put(&mut state, P0, "Badgermole Cub", Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 1);
    cast(&mut state, cub, &[]);
    settle_with(&mut state, |_, decision| match decision {
        Decision::ChooseTargets { .. } => Action::ChooseTarget(Target::Object(forest)),
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_earthbent(&state, forest, 1);
}

#[test]
fn ba_sing_se_can_earthbend_itself() {
    let mut state = forests();
    let ba_sing_se = put(&mut state, P0, BA_SING_SE, Zone::Battlefield);
    earthbend_with_ba_sing_se(&mut state, ba_sing_se, ba_sing_se);
    assert_earthbent(&state, ba_sing_se, 2);
    assert!(state.objects.get(ba_sing_se).tapped);
}

#[test]
fn ba_sing_se_earthbends_only_as_a_sorcery() {
    let mut state = forests();
    let ba_sing_se = put(&mut state, P0, BA_SING_SE, Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G, ManaColor::G], 2);
    assert!(activatable(&mut state, ba_sing_se, 0));
    cast(&mut state, elves, &[]);
    // With a spell on the stack the {2}{G} is still there, but it can't be
    // activated.
    assert_eq!(state.stack.len(), 1);
    assert!(!state.objects.get(ba_sing_se).tapped);
    assert!(!activatable(&mut state, ba_sing_se, 0));
    settled(&mut state);
    assert!(activatable(&mut state, ba_sing_se, 0));
}

#[test]
fn ba_sing_se_earthbent_land_returns_tapped_when_it_dies_or_is_exiled() {
    // Dies.
    let mut state = forests();
    let ba_sing_se = put(&mut state, P0, BA_SING_SE, Zone::Battlefield);
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    earthbend_with_ba_sing_se(&mut state, ba_sing_se, forest);
    assert_earthbent(&state, forest, 2);
    opponent_casts(&mut state, "Lightning Bolt", ManaColor::R, forest);
    assert_returned_tapped(&state, forest);
    assert_eq!(state.objects.get(forest).controller, P0);

    // Exiled, even after its source left.
    let mut state = forests();
    let ba_sing_se = put(&mut state, P0, BA_SING_SE, Zone::Battlefield);
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    earthbend_with_ba_sing_se(&mut state, ba_sing_se, forest);
    move_to(&mut state, ba_sing_se, Zone::Hand);
    opponent_casts(&mut state, "Swords to Plowshares", ManaColor::W, forest);
    assert_returned_tapped(&state, forest);

    // Returned to hand: it stays there.
    let mut state = forests();
    let ba_sing_se = put(&mut state, P0, BA_SING_SE, Zone::Battlefield);
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    earthbend_with_ba_sing_se(&mut state, ba_sing_se, forest);
    move_to(&mut state, forest, Zone::Hand);
    settled(&mut state);
    assert_eq!(zone(&state, forest), Zone::Hand);
}

#[test]
fn ba_sing_se_earthbend_does_nothing_when_its_target_is_gone() {
    let mut state = forests();
    let ba_sing_se = put(&mut state, P0, BA_SING_SE, Zone::Battlefield);
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    pool(&mut state, P0, &[ManaColor::G], 2);
    activate(&mut state, ba_sing_se, 0, &[Target::Object(forest)]);
    move_to(&mut state, forest, Zone::Hand);
    move_to(&mut state, forest, Zone::Battlefield);
    settled(&mut state);
    assert!(state.stack.is_empty());
    assert!(!is_creature(&state, forest));
    assert_eq!(plus_one_counters(&state, forest), 0);
}

// ---------------------------------------------------------------------------
// Earthbender Ascension
// ---------------------------------------------------------------------------

#[test]
fn earthbender_ascension_enters_earthbends_two_then_fetches_a_basic_tapped() {
    let mut state = forests();
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    let enemy = put(&mut state, P1, "Forest", Zone::Battlefield);
    let ascension = put(&mut state, P0, ASCENSION, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 2);
    cast(&mut state, ascension, &[]);
    let mut fetched = None;
    settle_with(&mut state, |state, decision| match decision {
        Decision::ChooseTargets { legal_targets, .. } => {
            // Earthbend's target: a land its controller controls.
            assert_eq!(legal_targets, vec![Target::Object(forest)]);
            assert!(!legal_targets.contains(&Target::Object(enemy)));
            Action::ChooseTarget(Target::Object(forest))
        }
        Decision::ChooseEffectTargets {
            player,
            legal_targets,
            selected_count: 0,
            ..
        } => {
            // Earthbend happens first, then the search.
            assert!(is_creature(state, forest));
            assert_eq!(player, P0);
            for target in &legal_targets {
                let Target::Object(card) = *target else {
                    panic!("{target:?}")
                };
                let def = &CARD_DEFS[state.objects.get(card).card_def as usize];
                assert!(def.is_land && def.supertypes.contains(&Supertype::Basic));
                assert_eq!(zone(state, card), Zone::Library);
            }
            let Target::Object(card) = legal_targets[0] else {
                unreachable!()
            };
            fetched = Some(card);
            Action::ChooseEffectTarget(legal_targets[0])
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_eq!(zone(&state, ascension), Zone::Battlefield);
    assert_earthbent(&state, forest, 2);
    let fetched = fetched.expect("searched");
    assert_eq!(zone(&state, fetched), Zone::Battlefield);
    assert!(state.objects.get(fetched).tapped, "enters tapped");
    assert!(!is_creature(&state, fetched));
    assert_eq!(library_len(&state, P0), 19);
    // The fetched land is a landfall: one quest counter.
    assert_eq!(quests(&state, ascension), 1);
}

#[test]
fn earthbender_ascension_enter_trigger_needs_a_land_to_target() {
    let mut state = forests();
    let ascension = put(&mut state, P0, ASCENSION, Zone::Hand);
    put(&mut state, P1, "Forest", Zone::Battlefield);
    pool(&mut state, P0, &[ManaColor::G], 2);
    cast(&mut state, ascension, &[]);
    // No land to earthbend: the trigger is removed, so no search either.
    settled(&mut state);
    assert_eq!(zone(&state, ascension), Zone::Battlefield);
    assert_eq!(library_len(&state, P0), 20);
    assert_eq!(state.players[0].battlefield, vec![ascension]);
    assert_eq!(quests(&state, ascension), 0);
}

#[test]
fn earthbender_ascension_enter_trigger_does_not_search_when_its_target_is_gone() {
    let mut state = forests();
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    let ascension = put(&mut state, P0, ASCENSION, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 2);
    cast(&mut state, ascension, &[]);
    match settle(&mut state) {
        Some(Decision::ChooseTargets { .. }) => {
            act(&mut state, Action::ChooseTarget(Target::Object(forest)))
        }
        other => panic!("expected the earthbend target, got {other:?}"),
    }
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    move_to(&mut state, forest, Zone::Hand);
    // The only target is illegal: the ability doesn't resolve (608.2b).
    settled(&mut state);
    assert_eq!(library_len(&state, P0), 20);
    assert_eq!(quests(&state, ascension), 0);
}

#[test]
fn earthbender_ascension_earthbent_land_returns_tapped_when_exiled() {
    let mut state = forests();
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    let ascension = put(&mut state, P0, ASCENSION, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 2);
    cast(&mut state, ascension, &[]);
    settle_with(&mut state, |_, decision| match decision {
        Decision::ChooseTargets { .. } => Action::ChooseTarget(Target::Object(forest)),
        Decision::ChooseEffectTargets { legal_targets, .. } => {
            Action::ChooseEffectTarget(legal_targets[0])
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_earthbent(&state, forest, 2);
    opponent_casts(&mut state, "Swords to Plowshares", ManaColor::W, forest);
    assert_returned_tapped(&state, forest);
    // Its return is a landfall too.
    assert_eq!(quests(&state, ascension), 2);
}

#[test]
fn earthbender_ascension_landfall_counts_quests_and_from_the_fourth_grows_a_creature() {
    let mut state = forests();
    let ascension = put(&mut state, P0, ASCENSION, Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    // Three lands: three quest counters, no reflexive trigger yet.
    lands_enter_together(&mut state, P0, "Forest", 3);
    settled(&mut state);
    assert_eq!(quests(&state, ascension), 3);
    // An opponent's land is not a landfall.
    lands_enter_together(&mut state, P1, "Forest", 1);
    settled(&mut state);
    assert_eq!(quests(&state, ascension), 3);
    // The fourth: when the counter is put on it, the reflexive trigger
    // targets a creature its controller controls.
    play(&mut state, "Forest");
    match settle(&mut state) {
        Some(Decision::ChooseTargets { legal_targets, .. }) => {
            assert_eq!(quests(&state, ascension), 4);
            assert!(legal_targets.contains(&Target::Object(elves)));
            assert!(!legal_targets.contains(&Target::Object(enemy)));
            act(&mut state, Action::ChooseTarget(Target::Object(elves)));
        }
        other => panic!("expected the reflexive target, got {other:?}"),
    }
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, elves), 1);
    assert_eq!(power_toughness(&state, elves), (2, 2));
    assert!(has(&state, elves, Keywords::TRAMPLE));
    assert!(!has(&state, enemy, Keywords::TRAMPLE));
    // The fifth triggers it again.
    lands_enter_together(&mut state, P0, "Forest", 1);
    let mut targeted = 0;
    settle_with(&mut state, |_, decision| match decision {
        Decision::ChooseTargets { .. } => {
            targeted += 1;
            Action::ChooseTarget(Target::Object(elves))
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_eq!(targeted, 1);
    assert_eq!(quests(&state, ascension), 5);
    assert_eq!(plus_one_counters(&state, elves), 2);
    // Trample lasts until end of turn; the counters stay.
    to_next_turn(&mut state);
    assert!(!has(&state, elves, Keywords::TRAMPLE));
    assert_eq!(power_toughness(&state, elves), (3, 3));
}

#[test]
fn earthbender_ascension_reflexive_trigger_needs_a_creature_to_target() {
    let mut state = forests();
    let ascension = put(&mut state, P0, ASCENSION, Zone::Battlefield);
    put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    lands_enter_together(&mut state, P0, "Forest", 4);
    // No creature its controller controls: the reflexive triggers are
    // removed without a prompt.
    settled(&mut state);
    assert_eq!(quests(&state, ascension), 4);
}

#[test]
fn earthbender_ascension_reflexive_trigger_uses_its_last_known_quest_counters() {
    let mut state = forests();
    let ascension = put(&mut state, P0, ASCENSION, Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    lands_enter_together(&mut state, P0, "Forest", 3);
    settled(&mut state);
    lands_enter_together(&mut state, P0, "Forest", 1);
    match settle(&mut state) {
        Some(Decision::ChooseTargets { .. }) => {
            act(&mut state, Action::ChooseTarget(Target::Object(elves)))
        }
        other => panic!("expected the reflexive target, got {other:?}"),
    }
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    // The enchantment leaves with four quest counters: the intervening "if"
    // reads its last known information as the trigger resolves.
    move_to(&mut state, ascension, Zone::Graveyard);
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, elves), 1);
    assert!(has(&state, elves, Keywords::TRAMPLE));
}

#[test]
fn earthbender_ascension_gone_before_its_landfall_resolves_gets_no_counter() {
    let mut state = forests();
    let ascension = put(&mut state, P0, ASCENSION, Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    lands_enter_together(&mut state, P0, "Forest", 3);
    settled(&mut state);
    lands_enter_together(&mut state, P0, "Forest", 1);
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    // No quest counter can be put on it, so "when you do" never happens.
    move_to(&mut state, ascension, Zone::Graveyard);
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, elves), 0);
    assert!(!has(&state, elves, Keywords::TRAMPLE));
}

// ---------------------------------------------------------------------------
// Elven Passage
// ---------------------------------------------------------------------------

/// Activates Elven Passage, then answers its search with the first basic
/// land offered (or with nothing) and its behold with `behold` (asserting
/// `options` options). Returns the land found.
fn passage_fetch(
    state: &mut GameState,
    passage: ObjectId,
    find: bool,
    behold: Option<(u16, u16)>,
) -> Option<ObjectId> {
    activate(state, passage, 0, &[]);
    let mut found = None;
    let mut asked = false;
    settle_with(state, |state, decision| match decision {
        Decision::ChooseEffectTargets {
            player,
            legal_targets,
            selected_count: 0,
            can_finish,
            ..
        } => {
            assert_eq!(player, P0);
            for target in &legal_targets {
                let Target::Object(card) = *target else {
                    panic!("{target:?}")
                };
                let def = &CARD_DEFS[state.objects.get(card).card_def as usize];
                assert!(def.is_land && def.supertypes.contains(&Supertype::Basic));
            }
            if find {
                let Target::Object(card) = legal_targets[0] else {
                    unreachable!()
                };
                found = Some(card);
                Action::ChooseEffectTarget(legal_targets[0])
            } else {
                assert!(can_finish);
                Action::FinishEffectSelection
            }
        }
        Decision::ChooseEffectOption {
            player,
            option_count,
            ..
        } => {
            let (options, answer) = behold.expect("no behold expected");
            assert_eq!(player, P0);
            assert_eq!(option_count, options);
            // The land is already on the battlefield, tapped.
            let land = found.expect("a land was found");
            assert_eq!(zone(state, land), Zone::Battlefield);
            assert!(state.objects.get(land).tapped);
            asked = true;
            Action::ChooseEffectOption(answer)
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_eq!(asked, behold.is_some());
    found
}

#[test]
fn elven_passage_pays_life_and_sacrifices_then_fetches_a_basic_tapped() {
    let mut state = forests();
    let passage = put(&mut state, P0, PASSAGE, Zone::Battlefield);
    // Instant speed, from a battlefield without any Elf.
    let land = passage_fetch(&mut state, passage, true, None).unwrap();
    assert_eq!(zone(&state, passage), Zone::Graveyard);
    assert_eq!(life(&state, P0), 19);
    assert_eq!(zone(&state, land), Zone::Battlefield);
    assert!(state.objects.get(land).tapped);
    assert_eq!(state.objects.get(land).controller, P0);
    assert_eq!(library_len(&state, P0), 19);
}

#[test]
fn elven_passage_beholding_an_elf_you_control_untaps_the_land() {
    let mut state = forests();
    let passage = put(&mut state, P0, PASSAGE, Zone::Battlefield);
    put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    // An opponent's Elf can't be beheld.
    put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let land = passage_fetch(&mut state, passage, true, Some((2, 1))).unwrap();
    assert!(!state.objects.get(land).tapped);
    // Choosing an Elf on the battlefield reveals nothing.
    assert!(state.known_hand_cards(P1, P0).is_empty());
}

#[test]
fn elven_passage_may_reveal_an_elf_card_from_hand() {
    let mut state = forests();
    let passage = put(&mut state, P0, PASSAGE, Zone::Battlefield);
    put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let card = put(&mut state, P0, "Llanowar Elves", Zone::Hand);
    put(&mut state, P0, "Forest", Zone::Hand);
    // Decline, then the Elf in play, then the Elf card in hand.
    let land = passage_fetch(&mut state, passage, true, Some((3, 2))).unwrap();
    assert!(!state.objects.get(land).tapped);
    assert_eq!(zone(&state, card), Zone::Hand);
    assert_eq!(state.known_hand_cards(P1, P0).len(), 1);
}

#[test]
fn elven_passage_declining_to_behold_leaves_the_land_tapped() {
    let mut state = forests();
    let passage = put(&mut state, P0, PASSAGE, Zone::Battlefield);
    put(&mut state, P0, "Llanowar Elves", Zone::Hand);
    let land = passage_fetch(&mut state, passage, true, Some((2, 0))).unwrap();
    assert!(state.objects.get(land).tapped);
    assert!(state.known_hand_cards(P1, P0).is_empty());
}

#[test]
fn elven_passage_finding_nothing_offers_no_behold() {
    let mut state = forests();
    let passage = put(&mut state, P0, PASSAGE, Zone::Battlefield);
    put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let battlefield = state.players[0].battlefield.len();
    assert_eq!(passage_fetch(&mut state, passage, false, None), None);
    assert_eq!(zone(&state, passage), Zone::Graveyard);
    assert_eq!(life(&state, P0), 19);
    assert_eq!(state.players[0].battlefield.len(), battlefield - 1);
    assert_eq!(library_len(&state, P0), 20);
}

#[test]
fn elven_passage_fetch_is_a_landfall() {
    let mut state = forests();
    let passage = put(&mut state, P0, PASSAGE, Zone::Battlefield);
    let chocobo = put(&mut state, P0, CHOCOBO, Zone::Battlefield);
    put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let land = passage_fetch(&mut state, passage, true, Some((2, 1))).unwrap();
    assert!(!state.objects.get(land).tapped);
    assert_eq!(plus_one_counters(&state, chocobo), 1);
}

// ---------------------------------------------------------------------------
// Batch 3 helpers
// ---------------------------------------------------------------------------

const NURSERY: &str = "Sapling Nursery";
const TREEFOLK: &str = "Treefolk Token";
const WORLDWAGON: &str = "Lumbering Worldwagon";
const RESOLVE: &str = "Meltstrider's Resolve";

fn def(name: &str) -> &'static CardDef {
    &CARD_DEFS[id(name) as usize]
}

/// Puts `count` tapped `name` lands onto `player`'s battlefield (they add no
/// mana).
fn tapped_lands(
    state: &mut GameState,
    player: PlayerId,
    name: &str,
    count: usize,
) -> Vec<ObjectId> {
    (0..count)
        .map(|_| {
            let land = put(state, player, name, Zone::Battlefield);
            state.objects.get_mut(land).tapped = true;
            land
        })
        .collect()
}

fn damage(state: &GameState, object: ObjectId) -> i32 {
    state.objects.get(object).damage as i32
}

fn attached_to(state: &GameState, aura: ObjectId) -> Option<ObjectId> {
    state
        .objects
        .get(aura)
        .v4
        .attached_to
        .map(|link| link.object)
}

/// Crews `vehicle` with `members`, then lets the animation resolve.
fn crew(state: &mut GameState, vehicle: ObjectId, members: &[ObjectId]) {
    assert!(activatable(state, vehicle, 0), "crew not activatable");
    act(state, Action::ActivateAbility(vehicle, 0));
    for &member in members {
        match next(state) {
            Decision::ChooseEffectTargets { legal_targets, .. } => {
                assert!(legal_targets.contains(&Target::Object(member)));
                act(state, Action::ChooseEffectTarget(Target::Object(member)));
            }
            other => panic!("expected a crew choice, got {other:?}"),
        }
    }
    if let Decision::ChooseEffectTargets {
        can_finish: true, ..
    } = next(state)
    {
        act(state, Action::FinishEffectSelection);
    }
    settled(state);
}

/// P0 attacks with `attackers`; the game plays on to P0's second main phase
/// with an empty stack. `answer` answers other choices.
fn attack_with(
    state: &mut GameState,
    attackers: Vec<ObjectId>,
    answer: impl FnMut(&GameState, &Decision) -> Option<Action>,
) {
    run_until(state, |s| s.step == Step::DeclareAttackers, |_, _| None);
    act(state, Action::DeclareAttackers(attackers));
    run_until(
        state,
        |s| {
            s.step == Step::Main2
                && s.stack.is_empty()
                && s.engine.pending_triggers.is_empty()
                && s.engine.pending_effect.is_none()
        },
        answer,
    );
}

/// P0 attacks with `attackers`; returns each attacker's legal blockers at
/// P1's declare-blockers decision.
fn to_blocks(state: &mut GameState, attackers: Vec<ObjectId>) -> Vec<(ObjectId, Vec<ObjectId>)> {
    run_until(state, |s| s.step == Step::DeclareAttackers, |_, _| None);
    act(state, Action::DeclareAttackers(attackers));
    for _ in 0..50 {
        match next(state) {
            Decision::DeclareBlockers { legal_blockers, .. } => return legal_blockers,
            Decision::CastSpellOrPass { .. } => act(state, Action::Pass),
            Decision::OrderTriggers { pending, .. } => {
                act(state, Action::OrderTriggers((0..pending.len()).collect()))
            }
            other => panic!("expected blockers, got {other:?}"),
        }
    }
    panic!("no declare-blockers decision");
}

/// Forges a control change of the permanent `object` to `to`.
fn give_control(state: &mut GameState, object: ObjectId, to: PlayerId) {
    let from = state.objects.get(object).controller;
    state.players[from.index()]
        .battlefield
        .retain(|&permanent| permanent != object);
    state.players[to.index()].battlefield.push(object);
    state.objects.get_mut(object).controller = to;
}

/// Casts Meltstrider's Resolve from P0's hand at `host` and resolves the
/// Aura spell. Returns the Aura and the next choice (its enter trigger's
/// target prompt, when it has one).
fn enchant(state: &mut GameState, host: ObjectId) -> (ObjectId, Option<Decision>) {
    let aura = put(state, P0, RESOLVE, Zone::Hand);
    pool(state, P0, &[ManaColor::G], 0);
    cast(state, aura, &[Target::Object(host)]);
    let decision = settle(state);
    (aura, decision)
}

/// `enchant`, answering the fight prompt with `target` (or declining).
fn enchant_and_fight(state: &mut GameState, host: ObjectId, target: Option<ObjectId>) -> ObjectId {
    let (aura, decision) = enchant(state, host);
    match (decision, target) {
        (Some(Decision::ChooseTargets { legal_targets, .. }), Some(target)) => {
            assert!(legal_targets.contains(&Target::Object(target)));
            act(state, Action::ChooseTarget(Target::Object(target)));
        }
        (
            Some(Decision::ChooseTargets {
                can_finish: true, ..
            }),
            None,
        ) => act(state, Action::FinishEffectSelection),
        (None, None) => {}
        (other, _) => panic!("unexpected choice: {other:?}"),
    }
    settled(state);
    aura
}

#[test]
fn w11_batch_three_definitions_are_full() {
    for name in [NURSERY, TREEFOLK, WORLDWAGON, RESOLVE] {
        assert_eq!(def(name).capability, CardCapability::Full, "{name}");
    }
    let treefolk = def(TREEFOLK);
    assert!(treefolk.is_token);
    assert_eq!((treefolk.power, treefolk.toughness), (Some(3), Some(4)));
    assert_eq!(treefolk.colors, [ManaColor::G]);
    assert_eq!(treefolk.subtypes, [Subtype::Treefolk]);
    assert_eq!(treefolk.keywords, Keywords::REACH);
    let nursery = def(NURSERY);
    assert_eq!(
        nursery.generic_cost_reduction,
        Some(GenericCostReductionDef {
            generic_per_count: 1,
            count: DynamicCountDef::ControllerBattlefieldSubtype(Subtype::Forest),
        })
    );
    assert_eq!(nursery.activated_abilities.len(), 1);
    assert!(!nursery.activated_abilities[0].sorcery_speed_only);
    let wagon = def(WORLDWAGON);
    assert_eq!(wagon.activated_abilities.len(), 1);
    assert_eq!((wagon.power, wagon.toughness), (Some(0), Some(4)));
    let resolve = def(RESOLVE);
    assert_eq!(resolve.target_spec, TargetSpec::ControlledCreature);
    assert_eq!(
        resolve.attachment,
        Some(AttachmentDef::AuraCreatureStatic(AuraCreatureStaticDef {
            power: 0,
            toughness: 2,
            keywords: Keywords::NONE,
            per_controlled_subtype: None,
        }))
    );
}

// ---------------------------------------------------------------------------
// Sapling Nursery and its Treefolk token
// ---------------------------------------------------------------------------

#[test]
fn sapling_nursery_costs_one_less_for_each_forest_you_control() {
    let mut state = forests();
    tapped_lands(&mut state, P0, "Forest", 5);
    tapped_lands(&mut state, P0, "Plains", 2);
    // An opponent's Forests don't count.
    tapped_lands(&mut state, P1, "Forest", 3);
    let nursery = put(&mut state, P0, NURSERY, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G, ManaColor::G], 0);
    assert!(
        !castable(&mut state, nursery),
        "five Forests leave {{1}}{{G}}{{G}}"
    );
    // A nonbasic land with the Forest type counts.
    tapped_lands(&mut state, P0, "Overgrown Tomb", 1);
    cast(&mut state, nursery, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, nursery), Zone::Battlefield);
    assert_eq!(mana(&state, P0, ManaColor::G), 0);
}

#[test]
fn sapling_nursery_affinity_reduces_only_generic_mana() {
    let mut state = forests();
    tapped_lands(&mut state, P0, "Forest", 9);
    let nursery = put(&mut state, P0, NURSERY, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 3);
    assert!(!castable(&mut state, nursery), "{{G}}{{G}} is still owed");
    pool(&mut state, P0, &[ManaColor::G], 0);
    cast(&mut state, nursery, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, nursery), Zone::Battlefield);
    assert_eq!(mana(&state, P0, ManaColor::G), 0);
    assert_eq!(mana(&state, P0, ManaColor::C), 3);
}

#[test]
fn sapling_nursery_landfall_creates_a_three_four_green_treefolk_with_reach() {
    let mut state = forests();
    put(&mut state, P0, NURSERY, Zone::Battlefield);
    // An opponent's land doesn't trigger it.
    lands_enter_together(&mut state, P1, "Forest", 1);
    priority(&mut state);
    assert!(state.stack.is_empty());
    assert!(battlefield_named(&state, P0, TREEFOLK).is_empty());
    assert!(battlefield_named(&state, P1, TREEFOLK).is_empty());
    play(&mut state, "Forest");
    settled(&mut state);
    let tokens = battlefield_named(&state, P0, TREEFOLK);
    assert_eq!(tokens.len(), 1);
    let token = tokens[0];
    assert!(is_creature(&state, token));
    assert_eq!(power_toughness(&state, token), (3, 4));
    assert!(has(&state, token, Keywords::REACH));
    assert!(engine::has_effective_subtype(
        &state,
        token,
        Subtype::Treefolk
    ));
    assert_eq!(state.objects.get(token).controller, P0);
    // Two lands entering together: one token each.
    lands_enter_together(&mut state, P0, "Forest", 2);
    settled(&mut state);
    assert_eq!(battlefield_named(&state, P0, TREEFOLK).len(), 3);
}

#[test]
fn sapling_nursery_exiles_itself_to_make_your_treefolk_and_forests_indestructible() {
    let mut state = forests();
    let nursery = put(&mut state, P0, NURSERY, Zone::Battlefield);
    let treefolk = put(&mut state, P0, TREEFOLK, Zone::Battlefield);
    let forest = put(&mut state, P0, "Forest", Zone::Battlefield);
    let tomb = put(&mut state, P0, "Overgrown Tomb", Zone::Battlefield);
    let plains = put(&mut state, P0, "Plains", Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let enemy_forest = put(&mut state, P1, "Forest", Zone::Battlefield);
    let enemy_treefolk = put(&mut state, P1, TREEFOLK, Zone::Battlefield);
    pool(&mut state, P0, &[ManaColor::G], 1);
    activate(&mut state, nursery, 0, &[]);
    // Exiling it is part of the cost.
    assert_eq!(zone(&state, nursery), Zone::Exile);
    settled(&mut state);
    for object in [treefolk, forest, tomb] {
        assert!(has(&state, object, Keywords::INDESTRUCTIBLE));
    }
    for object in [plains, elves, enemy_forest, enemy_treefolk] {
        assert!(!has(&state, object, Keywords::INDESTRUCTIBLE));
    }
    // Lethal damage doesn't destroy the Treefolk.
    opponent_casts(&mut state, "Lightning Bolt", ManaColor::R, treefolk);
    opponent_casts(&mut state, "Lightning Bolt", ManaColor::R, treefolk);
    assert_eq!(damage(&state, treefolk), 6);
    assert_eq!(zone(&state, treefolk), Zone::Battlefield);
    // Neither does "Destroy all creatures"; the others die.
    state.priority_player = P0;
    let wrath = put(&mut state, P0, "Wrath of God", Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W, ManaColor::W], 2);
    cast(&mut state, wrath, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, treefolk), Zone::Battlefield);
    assert_eq!(zone(&state, elves), Zone::Graveyard);
    assert!(battlefield_named(&state, P1, TREEFOLK).is_empty());
    // "Destroy target land" leaves the Forest.
    let mine = put(&mut state, P0, "Strip Mine", Zone::Battlefield);
    activate(&mut state, mine, 0, &[Target::Object(forest)]);
    settled(&mut state);
    assert_eq!(zone(&state, mine), Zone::Graveyard);
    assert_eq!(zone(&state, forest), Zone::Battlefield);
    // Until end of turn: its damage wears off at the same time (514.2).
    to_next_turn(&mut state);
    assert_eq!(zone(&state, treefolk), Zone::Battlefield);
    assert_eq!(damage(&state, treefolk), 0);
    for object in [treefolk, forest, tomb] {
        assert!(!has(&state, object, Keywords::INDESTRUCTIBLE));
    }
}

#[test]
fn sapling_nursery_indestructible_reaches_only_what_it_saw_as_it_resolved() {
    let mut state = forests();
    let nursery = put(&mut state, P0, NURSERY, Zone::Battlefield);
    put(&mut state, P0, NURSERY, Zone::Battlefield);
    pool(&mut state, P0, &[ManaColor::G], 1);
    activate(&mut state, nursery, 0, &[]);
    settled(&mut state);
    // The other Nursery's landfall makes a Treefolk after the resolution.
    let forest = play(&mut state, "Forest");
    settled(&mut state);
    let tokens = battlefield_named(&state, P0, TREEFOLK);
    assert_eq!(tokens.len(), 1);
    assert!(!has(&state, tokens[0], Keywords::INDESTRUCTIBLE));
    assert!(!has(&state, forest, Keywords::INDESTRUCTIBLE));
}

// ---------------------------------------------------------------------------
// Lumbering Worldwagon
// ---------------------------------------------------------------------------

#[test]
fn lumbering_worldwagon_power_is_the_number_of_lands_you_control() {
    let mut state = forests();
    let wagon = put(&mut state, P0, WORLDWAGON, Zone::Battlefield);
    assert!(!is_creature(&state, wagon), "a Vehicle until crewed");
    assert_eq!(power_toughness(&state, wagon), (0, 4));
    put(&mut state, P0, "Forest", Zone::Battlefield);
    put(&mut state, P0, "Overgrown Tomb", Zone::Battlefield);
    tapped_lands(&mut state, P0, "Plains", 1);
    // An opponent's lands don't count.
    put(&mut state, P1, "Forest", Zone::Battlefield);
    put(&mut state, P1, "Forest", Zone::Battlefield);
    assert_eq!(power_toughness(&state, wagon), (3, 4));
    let forest = play(&mut state, "Forest");
    settled(&mut state);
    assert_eq!(power_toughness(&state, wagon), (4, 4));
    move_to(&mut state, forest, Zone::Graveyard);
    assert_eq!(power_toughness(&state, wagon), (3, 4));
}

#[test]
fn lumbering_worldwagon_enters_and_may_fetch_a_basic_tapped() {
    let mut state = forests();
    let wagon = put(&mut state, P0, WORLDWAGON, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 2);
    cast(&mut state, wagon, &[]);
    let mut fetched = None;
    settle_with(&mut state, |state, decision| match decision {
        Decision::ChooseEffectOption {
            player,
            option_count,
            ..
        } => {
            assert_eq!(player, P0);
            assert_eq!(option_count, 2);
            Action::ChooseEffectOption(1)
        }
        Decision::ChooseEffectTargets {
            legal_targets,
            selected_count: 0,
            ..
        } => {
            let Target::Object(card) = legal_targets[0] else {
                panic!("{legal_targets:?}")
            };
            let def = &CARD_DEFS[state.objects.get(card).card_def as usize];
            assert!(def.is_land && def.supertypes.contains(&Supertype::Basic));
            fetched = Some(card);
            Action::ChooseEffectTarget(legal_targets[0])
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    let fetched = fetched.expect("searched");
    assert_eq!(zone(&state, wagon), Zone::Battlefield);
    assert_eq!(zone(&state, fetched), Zone::Battlefield);
    assert!(state.objects.get(fetched).tapped, "enters tapped");
    assert_eq!(library_len(&state, P0), 19);
    assert_eq!(power_toughness(&state, wagon), (1, 4));
}

#[test]
fn lumbering_worldwagon_search_is_optional_and_declining_does_not_shuffle() {
    let mut state = forests();
    put(&mut state, P0, "Plains", Zone::Library);
    let library = state.players[0].library.clone();
    let wagon = put(&mut state, P0, WORLDWAGON, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 2);
    cast(&mut state, wagon, &[]);
    settle_with(&mut state, |_, decision| match decision {
        Decision::ChooseEffectOption { .. } => Action::ChooseEffectOption(0),
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_eq!(zone(&state, wagon), Zone::Battlefield);
    assert_eq!(state.players[0].library, library);
    assert_eq!(power_toughness(&state, wagon), (0, 4));
}

#[test]
fn lumbering_worldwagon_crews_four_and_fetches_when_it_attacks() {
    let mut state = forests();
    let wagon = put(&mut state, P0, WORLDWAGON, Zone::Battlefield);
    put(&mut state, P0, "Forest", Zone::Battlefield);
    put(&mut state, P0, "Forest", Zone::Battlefield);
    let first = put(&mut state, P0, TREEFOLK, Zone::Battlefield);
    assert!(!activatable(&mut state, wagon, 0), "power 3 can't crew 4");
    let second = put(&mut state, P0, TREEFOLK, Zone::Battlefield);
    crew(&mut state, wagon, &[first, second]);
    assert!(state.objects.get(first).tapped);
    assert!(state.objects.get(second).tapped);
    assert!(is_creature(&state, wagon));
    assert!(engine::object_has_type(&state, wagon, CardType::Artifact));
    assert_eq!(power_toughness(&state, wagon), (2, 4));
    let mut fetched = None;
    attack_with(&mut state, vec![wagon], |_, decision| match decision {
        Decision::ChooseEffectOption { .. } => Some(Action::ChooseEffectOption(1)),
        Decision::ChooseEffectTargets {
            legal_targets,
            selected_count: 0,
            ..
        } => {
            fetched = Some(legal_targets[0]);
            Some(Action::ChooseEffectTarget(legal_targets[0]))
        }
        _ => None,
    });
    let Some(Target::Object(fetched)) = fetched else {
        panic!("the attack trigger searched")
    };
    assert_eq!(zone(&state, fetched), Zone::Battlefield);
    assert!(state.objects.get(fetched).tapped);
    // The fetched land counts before combat damage: three lands, three damage.
    assert_eq!(life(&state, P1), 17);
}

// ---------------------------------------------------------------------------
// Meltstrider's Resolve
// ---------------------------------------------------------------------------

#[test]
fn meltstriders_resolve_enchants_only_a_creature_you_control_for_plus_zero_plus_two() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let enemy = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    let aura = put(&mut state, P0, RESOLVE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 0);
    let mut probe = state.clone();
    assert!(castable(&mut probe, aura));
    act(&mut probe, Action::CastSpell(aura));
    match next(&mut probe) {
        Decision::ChooseTargets { legal_targets, .. } => {
            assert_eq!(legal_targets, vec![Target::Object(harmonizer)]);
            assert!(!legal_targets.contains(&Target::Object(enemy)));
        }
        other => panic!("expected targets, got {other:?}"),
    }
    let aura = enchant_and_fight(&mut state, harmonizer, None);
    assert_eq!(zone(&state, aura), Zone::Battlefield);
    assert_eq!(attached_to(&state, aura), Some(harmonizer));
    assert_eq!(power_toughness(&state, harmonizer), (4, 6));
    assert_eq!(damage(&state, enemy), 0);
}

#[test]
fn meltstriders_resolve_enchanted_creature_fights_up_to_one_opponent_creature() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let enemy = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    let (aura, decision) = enchant(&mut state, harmonizer);
    match decision {
        Some(Decision::ChooseTargets {
            player,
            legal_targets,
            can_finish,
            ..
        }) => {
            assert_eq!(player, P0);
            // Only a creature an opponent controls, and the target is optional.
            assert_eq!(legal_targets, vec![Target::Object(enemy)]);
            assert!(!legal_targets.contains(&Target::Object(elves)));
            assert!(can_finish);
        }
        other => panic!("expected the fight's target prompt, got {other:?}"),
    }
    act(&mut state, Action::ChooseTarget(Target::Object(enemy)));
    settled(&mut state);
    assert_eq!(zone(&state, enemy), Zone::Graveyard);
    assert_eq!(damage(&state, harmonizer), 1);
    assert_eq!(zone(&state, harmonizer), Zone::Battlefield);
    assert_eq!(attached_to(&state, aura), Some(harmonizer));
}

#[test]
fn meltstriders_resolve_fight_is_optional() {
    // Declined.
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let enemy = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    let aura = enchant_and_fight(&mut state, harmonizer, None);
    assert_eq!(zone(&state, enemy), Zone::Battlefield);
    assert_eq!(damage(&state, enemy), 0);
    assert_eq!(damage(&state, harmonizer), 0);
    assert_eq!(attached_to(&state, aura), Some(harmonizer));

    // Nothing to fight.
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let (aura, decision) = enchant(&mut state, harmonizer);
    match decision {
        None => {}
        Some(Decision::ChooseTargets {
            legal_targets,
            can_finish: true,
            ..
        }) if legal_targets.is_empty() => {
            act(&mut state, Action::FinishEffectSelection);
            settled(&mut state);
        }
        other => panic!("unexpected choice: {other:?}"),
    }
    assert_eq!(damage(&state, harmonizer), 0);
    assert_eq!(attached_to(&state, aura), Some(harmonizer));
    assert_eq!(power_toughness(&state, harmonizer), (4, 6));
}

#[test]
fn meltstriders_resolve_gone_before_its_trigger_resolves_its_last_host_still_fights() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let enemy = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    let (aura, decision) = enchant(&mut state, harmonizer);
    assert!(matches!(decision, Some(Decision::ChooseTargets { .. })));
    act(&mut state, Action::ChooseTarget(Target::Object(enemy)));
    priority(&mut state);
    assert_eq!(state.stack.len(), 1);
    move_to(&mut state, aura, Zone::Graveyard);
    settled(&mut state);
    assert_eq!(zone(&state, enemy), Zone::Graveyard);
    assert_eq!(damage(&state, harmonizer), 1);
    assert_eq!(power_toughness(&state, harmonizer), (4, 4));
}

#[test]
fn meltstriders_resolve_fight_deals_no_damage_when_either_creature_is_gone() {
    // The enchanted creature left.
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let enemy = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    let (aura, _) = enchant(&mut state, harmonizer);
    act(&mut state, Action::ChooseTarget(Target::Object(enemy)));
    priority(&mut state);
    move_to(&mut state, harmonizer, Zone::Hand);
    settled(&mut state);
    assert_eq!(zone(&state, aura), Zone::Graveyard);
    assert_eq!(zone(&state, enemy), Zone::Battlefield);
    assert_eq!(damage(&state, enemy), 0);

    // The target left.
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let enemy = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    let (aura, _) = enchant(&mut state, harmonizer);
    act(&mut state, Action::ChooseTarget(Target::Object(enemy)));
    priority(&mut state);
    move_to(&mut state, enemy, Zone::Hand);
    settled(&mut state);
    assert_eq!(damage(&state, harmonizer), 0);
    assert_eq!(attached_to(&state, aura), Some(harmonizer));
}

#[test]
fn meltstriders_resolve_enchanted_creature_cant_be_blocked_by_more_than_one_creature() {
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let treefolk = put(&mut state, P0, TREEFOLK, Zone::Battlefield);
    let first = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    let second = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    enchant_and_fight(&mut state, harmonizer, None);
    let legal = to_blocks(&mut state, vec![harmonizer, treefolk]);
    for (attacker, blockers) in &legal {
        assert!(
            blockers.contains(&first) && blockers.contains(&second),
            "{attacker}"
        );
    }
    // Two blockers on the enchanted creature are refused; two on the other
    // attacker are fine.
    let error = engine::step(
        &mut state.clone(),
        Action::DeclareBlockers(vec![(first, harmonizer), (second, harmonizer)]),
    )
    .unwrap_err();
    assert!(error.contains("more than 1"), "{error}");
    engine::step(
        &mut state.clone(),
        Action::DeclareBlockers(vec![(first, treefolk), (second, treefolk)]),
    )
    .unwrap();
    // The policy surface offers no block of it by two creatures.
    let mut probe = state.clone();
    let mut surface = HarnessSurfaceV2::new();
    let mut offered = Vec::new();
    for _ in 0..4 {
        let decision = surface.next_decision(&mut probe);
        let SurfaceDecision::DeclareBlockersForAttacker { attacker, .. } = decision else {
            panic!("expected a per-attacker block decision, got {decision:?}")
        };
        let candidates = legal_action_candidates_v1(&decision, &probe).unwrap();
        let sizes: Vec<usize> = candidates
            .iter()
            .map(|candidate| match &candidate.surface_action {
                SurfaceAction::DeclareBlockersForAttacker(blockers) => blockers.len(),
                other => panic!("{other:?}"),
            })
            .collect();
        offered.push((attacker, sizes));
        surface
            .apply(
                &mut probe,
                SurfaceAction::DeclareBlockersForAttacker(Vec::new()),
            )
            .unwrap();
        if offered.len() == 2 {
            break;
        }
    }
    for (attacker, sizes) in &offered {
        let largest = sizes.iter().copied().max().unwrap();
        if *attacker == harmonizer {
            assert_eq!(largest, 1, "{sizes:?}");
            assert_eq!(sizes.len(), 3, "no block, or either Inspector");
        } else {
            assert_eq!(largest, 2, "{sizes:?}");
        }
    }
    assert_eq!(offered.len(), 2);
    // One blocker is a legal block.
    act(
        &mut state,
        Action::DeclareBlockers(vec![(first, harmonizer)]),
    );
    run_until(&mut state, |s| s.step == Step::Main2, |_, _| None);
    assert_eq!(zone(&state, first), Zone::Graveyard);
    assert_eq!(zone(&state, harmonizer), Zone::Battlefield);
    assert_eq!(life(&state, P1), 17);
}

#[test]
fn meltstriders_resolve_needs_its_controller_to_control_the_enchanted_creature() {
    // Control of the host changes: the Aura is put into the graveyard.
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let aura = enchant_and_fight(&mut state, harmonizer, None);
    assert_eq!(attached_to(&state, aura), Some(harmonizer));
    give_control(&mut state, harmonizer, P1);
    // The next state-based action check (after a land drop) sees it.
    play(&mut state, "Forest");
    settled(&mut state);
    assert_eq!(zone(&state, aura), Zone::Graveyard);
    assert_eq!(zone(&state, harmonizer), Zone::Battlefield);
    assert_eq!(power_toughness(&state, harmonizer), (4, 4));

    // Control changes while the Aura spell is on the stack: its target is
    // illegal, so it doesn't resolve.
    let mut state = forests();
    let harmonizer = put(&mut state, P0, HARMONIZER, Zone::Battlefield);
    let aura = put(&mut state, P0, RESOLVE, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 0);
    cast(&mut state, aura, &[Target::Object(harmonizer)]);
    priority(&mut state);
    give_control(&mut state, harmonizer, P1);
    settled(&mut state);
    assert_eq!(zone(&state, aura), Zone::Graveyard);
    assert_eq!(power_toughness(&state, harmonizer), (4, 4));
}

// ---------------------------------------------------------------------------
// Batch 4: Esper Origins // Summon: Esper Maduin
// ---------------------------------------------------------------------------

const ORIGINS: &str = "Esper Origins";
const MADUIN: &str = "Summon: Esper Maduin";

fn finality(state: &GameState, object: ObjectId) -> u16 {
    state
        .objects
        .get(object)
        .v4
        .creature_upgrade
        .as_ref()
        .map_or(0, |upgrade| upgrade.finality)
}

fn lore(state: &GameState, object: ObjectId) -> i16 {
    state.objects.get(object).counters.lore
}

fn face(state: &GameState, object: ObjectId) -> u8 {
    state.objects.get(object).v4.face_index
}

/// Answers a surveil 2: the cards of `to_graveyard` go to the graveyard;
/// the others stay on top, in their current order.
fn surveil(to_graveyard: &[ObjectId]) -> impl FnMut(&GameState, &Decision) -> Option<Action> {
    let to_graveyard: Vec<Target> = to_graveyard.iter().copied().map(Target::Object).collect();
    let mut chosen: Vec<Target> = Vec::new();
    move |_, decision| match decision {
        // First the cards for the graveyard (any number of them) ...
        Decision::ChooseEffectTargets {
            min_targets: 0,
            legal_targets,
            ..
        } => match to_graveyard
            .iter()
            .find(|target| legal_targets.contains(target) && !chosen.contains(target))
        {
            Some(&target) => {
                chosen.push(target);
                Some(Action::ChooseEffectTarget(target))
            }
            None => Some(Action::FinishEffectSelection),
        },
        // ... then the order of the kept cards, top first.
        Decision::ChooseEffectTargets { legal_targets, .. } => {
            let target = legal_targets
                .iter()
                .copied()
                .find(|target| !chosen.contains(target))
                .expect("a kept card to order");
            chosen.push(target);
            Some(Action::ChooseEffectTarget(target))
        }
        _ => None,
    }
}

/// Settles, answering Esper Origins' surveil with `to_graveyard`.
fn settle_surveil(state: &mut GameState, to_graveyard: &[ObjectId]) {
    let mut answer = surveil(to_graveyard);
    while let Some(decision) = settle(state) {
        let action =
            answer(state, &decision).unwrap_or_else(|| panic!("unexpected choice: {decision:?}"));
        act(state, action);
    }
}

/// The top `count` cards of `player`'s library.
fn library_top(state: &GameState, player: PlayerId, count: usize) -> Vec<ObjectId> {
    state.players[player.index()].library[..count].to_vec()
}

/// P0 casts Esper Origins from the graveyard by flashback ({3}{G}), mills
/// the surveilled cards and stops when Summon: Esper Maduin is on the
/// battlefield (its chapter I ability not yet resolved).
fn flashback_origins(state: &mut GameState) -> ObjectId {
    let origins = put(state, P0, ORIGINS, Zone::Graveyard);
    pool(state, P0, &[ManaColor::G], 3);
    cast(state, origins, &[]);
    assert_eq!(zone(state, origins), Zone::Stack);
    let top = state.players[P0.index()].library.clone();
    let mut answer = surveil(&top[..top.len().min(2)]);
    run_until(
        state,
        |s| s.objects.get(origins).zone == Zone::Battlefield,
        |s, decision| answer(s, decision),
    );
    origins
}

#[test]
fn w11_batch_four_definitions_are_full() {
    let origins = def(ORIGINS);
    assert_eq!(origins.capability, CardCapability::Full);
    assert_eq!(origins.types, [CardType::Sorcery]);
    assert_eq!(origins.colors, [ManaColor::G]);
    assert_eq!((origins.cost.generic, origins.cost.pips.len()), (1, 1));
    assert_eq!(origins.target_spec, TargetSpec::None);
    assert!(origins.flashback.is_some());
    let back = origins.transform_face.as_ref().expect("a back face");
    assert_eq!(back.name, MADUIN);
    assert_eq!(back.types, [CardType::Enchantment, CardType::Creature]);
    assert_eq!(back.subtypes, [Subtype::Saga, Subtype::Elemental]);
    assert_eq!(back.colors, [ManaColor::G]);
    assert_eq!((back.power, back.toughness), (Some(4), Some(4)));
    assert_eq!(back.keywords, Keywords::NONE);
    assert_eq!(
        origins.saga.as_ref().map(|saga| saga.chapter_effects.len()),
        Some(3)
    );
    // The chapters belong to the back face only.
    assert!(origins.saga_for_face(0).is_none());
    assert!(origins.saga_for_face(1).is_some());
    assert_eq!(
        mtg_kernel::card_def::card_id_by_visible_name(MADUIN),
        Some((id(ORIGINS), 1))
    );
}

#[test]
fn esper_origins_from_hand_surveils_two_gains_two_and_goes_to_the_graveyard() {
    let mut state = forests();
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Library);
    let second = state.players[P0.index()].library[1];
    let origins = put(&mut state, P0, ORIGINS, Zone::Hand);
    // {1}{G}: the flashback cost is not needed from hand.
    pool(&mut state, P0, &[ManaColor::G], 1);
    cast(&mut state, origins, &[]);
    let mut seen = Vec::new();
    let mut answer = surveil(&[elves]);
    settle_with(&mut state, |s, decision| {
        if let Decision::ChooseEffectTargets { legal_targets, .. } = &decision {
            seen.push(legal_targets.clone());
        }
        answer(s, &decision).unwrap_or_else(|| panic!("unexpected choice: {decision:?}"))
    });
    // Surveil 2 looked at the top two cards; the Elves went to the graveyard.
    assert_eq!(
        seen.first(),
        Some(&vec![Target::Object(elves), Target::Object(second)])
    );
    assert_eq!(zone(&state, elves), Zone::Graveyard);
    assert_eq!(state.players[P0.index()].library[0], second);
    assert_eq!(life(&state, P0), 22);
    // Not cast from a graveyard: it is put into its owner's graveyard.
    assert_eq!(zone(&state, origins), Zone::Graveyard);
    assert_eq!(face(&state, origins), 0);
    assert_eq!(finality(&state, origins), 0);
    assert!(state.players[P0.index()].battlefield.is_empty());
}

#[test]
fn esper_origins_flashback_costs_three_and_green_from_the_graveyard() {
    let mut state = forests();
    let origins = put(&mut state, P0, ORIGINS, Zone::Graveyard);
    pool(&mut state, P0, &[ManaColor::G], 1);
    assert!(
        !castable(&mut state, origins),
        "{{1}}{{G}} does not pay {{3}}{{G}}"
    );
    pool(&mut state, P0, &[], 2);
    assert!(castable(&mut state, origins));
}

#[test]
fn esper_origins_flashback_exiles_it_and_returns_summon_esper_maduin_with_a_finality_counter() {
    let mut state = forests();
    let top = library_top(&state, P0, 2);
    let origins = flashback_origins(&mut state);
    for card in top {
        assert_eq!(zone(&state, card), Zone::Graveyard, "surveilled");
    }
    assert_eq!(life(&state, P0), 22);
    assert_eq!(mana(&state, P0, ManaColor::G), 0);
    assert_eq!(mana(&state, P0, ManaColor::C), 0);
    // Exiled, then returned transformed under its owner's control.
    assert_eq!(state.objects.get(origins).controller, P0);
    assert!(state.players[P0.index()].battlefield.contains(&origins));
    assert!(!state.exile.contains(&origins));
    assert!(!state.players[P0.index()].graveyard.contains(&origins));
    assert_eq!(face(&state, origins), 1);
    assert_eq!(engine::effective_name(&state, origins), MADUIN);
    assert!(is_creature(&state, origins));
    assert!(engine::object_has_type(
        &state,
        origins,
        CardType::Enchantment
    ));
    assert!(!engine::object_has_type(&state, origins, CardType::Sorcery));
    assert!(engine::has_effective_subtype(
        &state,
        origins,
        Subtype::Saga
    ));
    assert!(engine::has_effective_subtype(
        &state,
        origins,
        Subtype::Elemental
    ));
    assert_eq!(power_toughness(&state, origins), (4, 4));
    assert_eq!(finality(&state, origins), 1);
    // It entered with a lore counter: chapter I triggered.
    assert_eq!(lore(&state, origins), 1);
    let chapter_one = def(ORIGINS).saga.as_ref().unwrap().chapter_effects[0]();
    let item = state.stack.last().expect("chapter I");
    assert_eq!(item.source, origins);
    assert_eq!(item.controller, P0);
    assert_eq!(item.inline_effect.as_ref(), Some(&chapter_one));
}

#[test]
fn esper_origins_cast_by_the_opponent_returns_on_their_side() {
    // Every clause is relative to the spell: P1 surveils its own library,
    // gains the life and gets the permanent.
    let mut state = forests();
    let origins = put(&mut state, P1, ORIGINS, Zone::Graveyard);
    state.active_player = P1;
    state.priority_player = P1;
    pool(&mut state, P1, &[ManaColor::G], 3);
    cast(&mut state, origins, &[]);
    let top = library_top(&state, P1, 2);
    let mut answer = surveil(&top);
    run_until(
        &mut state,
        |s| s.objects.get(origins).zone == Zone::Battlefield,
        |s, decision| answer(s, decision),
    );
    for card in top {
        assert_eq!(zone(&state, card), Zone::Graveyard);
        assert!(state.players[P1.index()].graveyard.contains(&card));
    }
    assert_eq!(state.objects.get(origins).controller, P1);
    assert!(state.players[P1.index()].battlefield.contains(&origins));
    assert!(state.players[P0.index()].battlefield.is_empty());
    assert_eq!(life(&state, P1), 22);
    assert_eq!(life(&state, P0), 20);
    assert_eq!(face(&state, origins), 1);
    assert_eq!(finality(&state, origins), 1);
    assert_eq!(state.stack.last().map(|item| item.controller), Some(P1));
}

#[test]
fn summon_esper_maduin_chapter_one_puts_a_revealed_permanent_card_into_your_hand() {
    let mut state = forests();
    let origins = flashback_origins(&mut state);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Library);
    let hand = state.players[P0.index()].hand.len();
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Hand);
    assert_eq!(state.players[P0.index()].hand.len(), hand + 1);
    // It was revealed: the opponent knows the card in that hand.
    assert!(state
        .known_hand_cards(P1, P0)
        .iter()
        .any(|entry| entry.object == elves));
    assert_eq!(lore(&state, origins), 1);
    assert_eq!(zone(&state, origins), Zone::Battlefield);
}

#[test]
fn summon_esper_maduin_chapter_one_leaves_a_revealed_nonpermanent_card_on_top() {
    let mut state = forests();
    flashback_origins(&mut state);
    let bolt = put(&mut state, P0, "Lightning Bolt", Zone::Library);
    let hand = state.players[P0.index()].hand.clone();
    settled(&mut state);
    assert_eq!(zone(&state, bolt), Zone::Library);
    assert_eq!(state.players[P0.index()].library[0], bolt);
    assert_eq!(state.players[P0.index()].hand, hand);
    // Revealed to both players.
    for observer in [P0, P1] {
        assert!(
            state
                .known_library_cards(observer, P0)
                .iter()
                .any(|entry| entry.position == 0 && entry.object == bolt),
            "{observer:?}"
        );
    }
}

#[test]
fn summon_esper_maduin_chapter_one_with_an_empty_library_does_nothing() {
    // An empty library: the surveil looks at nothing (no choice), the spell
    // resolves at once, and chapter I reveals nothing.
    let mut state = game(&[]);
    let origins = put(&mut state, P0, ORIGINS, Zone::Graveyard);
    pool(&mut state, P0, &[ManaColor::G], 3);
    cast(&mut state, origins, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, origins), Zone::Battlefield);
    assert_eq!(face(&state, origins), 1);
    assert_eq!(finality(&state, origins), 1);
    assert_eq!(lore(&state, origins), 1);
    assert_eq!(life(&state, P0), 22);
    assert!(state.players[P0.index()].hand.is_empty());

    // From hand with an empty library, it still goes to the graveyard.
    let mut state = game(&[]);
    let origins = put(&mut state, P0, ORIGINS, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 1);
    cast(&mut state, origins, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, origins), Zone::Graveyard);
    assert_eq!(life(&state, P0), 22);
}

#[test]
fn summon_esper_maduin_chapter_two_adds_two_green_then_chapter_three_pumps_the_team() {
    let mut state = forests();
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let inspector = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    let origins = flashback_origins(&mut state);
    settled(&mut state);
    assert_eq!(lore(&state, origins), 1);

    // P0's next precombat main phase: a lore counter, chapter II.
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P1);
    assert_eq!(lore(&state, origins), 1, "not on the opponent's turn");
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P0);
    assert_eq!(lore(&state, origins), 2);
    let green = mana(&state, P0, ManaColor::G);
    settled(&mut state);
    assert_eq!(mana(&state, P0, ManaColor::G), green + 2);
    assert_eq!(zone(&state, origins), Zone::Battlefield);
    assert_eq!(power_toughness(&state, elves), (1, 1));

    // The next one: chapter III, then the Saga is sacrificed and its
    // finality counter exiles it instead.
    to_next_turn(&mut state);
    to_next_turn(&mut state);
    assert_eq!(state.active_player, P0);
    assert_eq!(lore(&state, origins), 3);
    settled(&mut state);
    assert_eq!(power_toughness(&state, elves), (3, 3));
    assert!(has(&state, elves, Keywords::TRAMPLE));
    assert_eq!(
        power_toughness(&state, inspector),
        (1, 2),
        "not the opponent's"
    );
    assert!(!has(&state, inspector, Keywords::TRAMPLE));
    // "Other creatures": nothing was installed on Maduin itself.
    assert!(
        !state.engine.until_end_of_turn.iter().any(|effect| matches!(
            effect,
            engine::UntilEndOfTurnEffect::ResolvedObjectEffect { object_id, .. }
                | engine::UntilEndOfTurnEffect::ResolvedObjectKeywordEffect { object_id, .. }
                if *object_id == origins
        ))
    );
    assert_eq!(zone(&state, origins), Zone::Exile);
    assert!(state.exile.contains(&origins));
    assert!(!state.players[P0.index()].graveyard.contains(&origins));
    assert_eq!(
        face(&state, origins),
        0,
        "a card in exile has its front face up"
    );
    // A creature arriving later this turn is not affected.
    let late = put(&mut state, P0, "Llanowar Elves", Zone::Hand);
    move_to(&mut state, late, Zone::Battlefield);
    settled(&mut state);
    assert_eq!(power_toughness(&state, late), (1, 1));
    assert!(!has(&state, late, Keywords::TRAMPLE));
    // Until end of turn.
    to_next_turn(&mut state);
    assert_eq!(power_toughness(&state, elves), (1, 1));
    assert!(!has(&state, elves, Keywords::TRAMPLE));
}

#[test]
fn summon_esper_maduin_chapter_three_pumps_creatures_even_after_the_saga_is_gone() {
    // Chapter III on the stack; the Saga is exiled in response. The ability
    // still resolves, and every creature its controller controls is "other".
    let mut state = forests();
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let origins = flashback_origins(&mut state);
    settled(&mut state);
    to_next_turn(&mut state);
    to_next_turn(&mut state);
    settled(&mut state);
    to_next_turn(&mut state);
    to_next_turn(&mut state);
    assert_eq!(lore(&state, origins), 3);
    let chapter_three = def(ORIGINS).saga.as_ref().unwrap().chapter_effects[2]();
    assert_eq!(
        state
            .stack
            .last()
            .and_then(|item| item.inline_effect.as_ref()),
        Some(&chapter_three)
    );
    let swords = put(&mut state, P0, "Swords to Plowshares", Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 0);
    cast(&mut state, swords, &[Target::Object(origins)]);
    settled(&mut state);
    assert_eq!(zone(&state, origins), Zone::Exile);
    assert_eq!(life(&state, P0), 22 + 4, "Swords: life equal to its power");
    assert_eq!(power_toughness(&state, elves), (3, 3));
    assert!(has(&state, elves, Keywords::TRAMPLE));
}

#[test]
fn summon_esper_maduin_finality_counter_exiles_it_when_it_is_destroyed() {
    let mut state = forests();
    let origins = flashback_origins(&mut state);
    settled(&mut state);
    let wrath = put(&mut state, P0, "Wrath of God", Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W, ManaColor::W], 2);
    cast(&mut state, wrath, &[]);
    settled(&mut state);
    assert_eq!(zone(&state, origins), Zone::Exile);
    assert!(!state.players[P0.index()].graveyard.contains(&origins));
    assert_eq!(face(&state, origins), 0);
}

#[test]
fn summon_esper_maduin_returned_to_hand_is_esper_origins_again() {
    let mut state = forests();
    let origins = flashback_origins(&mut state);
    settled(&mut state);
    move_to(&mut state, origins, Zone::Hand);
    assert_eq!(face(&state, origins), 0);
    assert_eq!(engine::effective_name(&state, origins), ORIGINS);
    assert_eq!(finality(&state, origins), 0, "counters do not follow it");
    assert_eq!(lore(&state, origins), 0);
    // Cast from hand, it is an ordinary sorcery that ends in the graveyard.
    pool(&mut state, P0, &[ManaColor::G], 1);
    cast(&mut state, origins, &[]);
    let top = library_top(&state, P0, 2);
    settle_surveil(&mut state, &top);
    assert_eq!(zone(&state, origins), Zone::Graveyard);
    assert_eq!(face(&state, origins), 0);
    assert_eq!(life(&state, P0), 24);
}

// ---------------------------------------------------------------------------
// Review fixes: earthbend return controller, changeling Elves in hand
// ---------------------------------------------------------------------------

/// CR 701.66a: earthbend's delayed trigger reads "When that land dies or is
/// put into exile, return it to the battlefield tapped under your control."
/// A land P0 controls but P1 owns, earthbent by P0, comes back under P0's
/// control, not its owner's.
#[test]
fn earthbent_land_returns_under_the_earthbending_players_control() {
    let mut state = forests();
    let ba_sing_se = put(&mut state, P0, BA_SING_SE, Zone::Battlefield);
    let borrowed = put(&mut state, P1, "Forest", Zone::Battlefield);
    give_control(&mut state, borrowed, P0);
    assert_eq!(state.objects.get(borrowed).owner, P1);
    earthbend_with_ba_sing_se(&mut state, ba_sing_se, borrowed);
    assert_earthbent(&state, borrowed, 2);
    opponent_casts(&mut state, "Lightning Bolt", ManaColor::R, borrowed);
    assert_returned_tapped(&state, borrowed);
    assert_eq!(state.objects.get(borrowed).owner, P1);
    assert_eq!(
        state.objects.get(borrowed).controller,
        P0,
        "701.66a: returns under the earthbending player's control"
    );
    assert!(state.players[P0.index()].battlefield.contains(&borrowed));
    assert!(!state.players[P1.index()].battlefield.contains(&borrowed));
}

/// The same return through exile, from Earthbender Ascension's enter
/// trigger: the borrowed land comes back under P0's control, so it is a
/// landfall for P0's Ascension.
#[test]
fn earthbender_ascension_exiled_borrowed_land_returns_under_its_earthbenders_control() {
    let mut state = forests();
    let borrowed = put(&mut state, P1, "Forest", Zone::Battlefield);
    give_control(&mut state, borrowed, P0);
    let ascension = put(&mut state, P0, ASCENSION, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::G], 2);
    cast(&mut state, ascension, &[]);
    settle_with(&mut state, |_, decision| match decision {
        Decision::ChooseTargets { legal_targets, .. } => {
            assert_eq!(legal_targets, vec![Target::Object(borrowed)]);
            Action::ChooseTarget(Target::Object(borrowed))
        }
        Decision::ChooseEffectTargets { legal_targets, .. } => {
            Action::ChooseEffectTarget(legal_targets[0])
        }
        other => panic!("unexpected choice: {other:?}"),
    });
    assert_earthbent(&state, borrowed, 2);
    assert_eq!(quests(&state, ascension), 1);
    opponent_casts(&mut state, "Swords to Plowshares", ManaColor::W, borrowed);
    assert_returned_tapped(&state, borrowed);
    assert_eq!(state.objects.get(borrowed).owner, P1);
    assert_eq!(state.objects.get(borrowed).controller, P0);
    assert!(state.players[P0.index()].battlefield.contains(&borrowed));
    // "Whenever a land you control enters": P0's landfall.
    assert_eq!(quests(&state, ascension), 2);
}

/// 702.73a: changeling gives a card every creature type in every zone, so a
/// changeling card in hand is an Elf card Elven Passage's controller may
/// reveal to behold an Elf (701.4a).
#[test]
fn elven_passage_may_reveal_a_changeling_card_from_hand() {
    let mut state = forests();
    let passage = put(&mut state, P0, PASSAGE, Zone::Battlefield);
    let vandal = put(&mut state, P0, "Masked Vandal", Zone::Hand);
    assert!(
        Subtype::Elf.is_in_subtype_ids(&state.objects.get(vandal).v4.effective_subtype_ids),
        "Masked Vandal (changeling) is an Elf"
    );
    // Decline, or reveal Masked Vandal.
    let land = passage_fetch(&mut state, passage, true, Some((2, 1))).unwrap();
    assert!(!state.objects.get(land).tapped);
    assert_eq!(zone(&state, vandal), Zone::Hand);
    assert_eq!(state.known_hand_cards(P1, P0).len(), 1);
}
