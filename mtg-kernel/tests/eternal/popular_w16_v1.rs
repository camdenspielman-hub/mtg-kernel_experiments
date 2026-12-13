//! Rules tests for the December 2026 Standard top-10 lane w16:
//! Dimir Reanimator.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::{
    card_id_by_name, AltCostCondition, CardCapability, CardType, CostComponent, Subtype, CARD_DEFS,
};
use mtg_kernel::engine::{self, Action, CastMode, Decision, OptionalCostChoice};
use mtg_kernel::event::{self, ProposedEvent};
use mtg_kernel::ids::{ObjectId, PlayerId};
use mtg_kernel::mana::{ManaColor, Pip};
use mtg_kernel::popular_w16_v1;
use mtg_kernel::state::{GameObject, GameState, ObjectStateV4, Step, Target, Zone};

const CARDS: &[&str] = &[
    "Deceit",
    "Theorix Charm",
    "Uldaros Theorix",
    "Winternight Stories",
    "Doomsday Excruciator",
];

const DECEIT: &str = "Deceit";
const CHARM: &str = "Theorix Charm";
const STORIES: &str = "Winternight Stories";
/// A creature card for "unless you discard a creature card" (1/2).
const INSPECTOR: &str = "Thraben Inspector";
/// A noncreature spell to counter.
const STONE: &str = "Mind Stone";
/// A 3/4 creature for harmonize and the -2/-2.
const ENDURANCE: &str = "Endurance";
/// A 6/6 creature: more power than the harmonize cost's generic mana.
const AKROMA: &str = "Akroma, Angel of Wrath";
/// A 0/1 creature: no reduction.
const ENCHANTRESS: &str = "Argothian Enchantress";
/// A 1/1 mana creature.
const ELVES: &str = "Llanowar Elves";

const P0: PlayerId = PlayerId::P0;
const P1: PlayerId = PlayerId::P1;

#[test]
fn w16_cards_are_registered() {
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
        0x5046_0000_0000 + 0x1601,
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

fn empty_pool(state: &mut GameState, player: PlayerId) {
    state.players[player.index()].mana_pool = [0; 6];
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

/// Settles, answering every interrupting choice with its first answer.
fn resolve_all(state: &mut GameState) {
    while let Some(decision) = settle(state) {
        let action = first_answer(decision);
        act(state, action);
    }
}

fn priority(state: &mut GameState) -> Vec<ObjectId> {
    match next(state) {
        Decision::CastSpellOrPass {
            castable_spells, ..
        } => castable_spells,
        other => panic!("expected priority, got {other:?}"),
    }
}

fn castable(state: &mut GameState, spell: ObjectId) -> bool {
    priority(state).contains(&spell)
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

fn pass_until(state: &mut GameState, stop: impl Fn(&GameState) -> bool) {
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

/// Plays on to the next turn's first main phase.
fn to_next_turn(state: &mut GameState) {
    let turn = state.turn;
    let active = state.active_player;
    pass_until(state, |s| {
        (s.turn != turn || s.active_player != active) && s.step == Step::Main1
    });
}

// ---- Definitions --------------------------------------------------------------

#[test]
fn w16_batch_one_cards_are_full_with_their_printed_characteristics() {
    for name in [CHARM, STORIES] {
        let def = &CARD_DEFS[usize::from(id(name))];
        assert_eq!(def.capability, CardCapability::Full, "{name}");
        assert!(def.is_executable(), "{name}");
        assert!(def.has_full_support(), "{name}");
    }
    let charm = &CARD_DEFS[usize::from(id(CHARM))];
    assert_eq!(charm.types, &[CardType::Instant]);
    assert_eq!(charm.mana_value, 2);
    assert!(
        charm.mode2.is_some() && charm.mode3.is_some(),
        "three modes"
    );
    let stories = &CARD_DEFS[usize::from(id(STORIES))];
    assert_eq!(stories.types, &[CardType::Sorcery]);
    assert_eq!(stories.mana_value, 3);
    assert!(stories.flashback.is_some(), "harmonize cost");
}

// ---- Theorix Charm ----------------------------------------------------------------

/// Casts Theorix Charm for `player` choosing `mode`, then its target if any.
fn cast_charm(
    state: &mut GameState,
    player: PlayerId,
    mode: u8,
    target: Option<Target>,
) -> ObjectId {
    let charm = put(state, player, CHARM, Zone::Hand);
    pool(state, player, &[ManaColor::U, ManaColor::B], 0);
    cast(state, charm);
    let Decision::ChooseSpellMode { legal_modes, .. } = next(state) else {
        panic!("Theorix Charm chooses one mode");
    };
    assert!(legal_modes.contains(&mode), "{mode} not in {legal_modes:?}");
    act(state, Action::ChooseSpellMode(mode));
    if let Some(target) = target {
        choose_target(state, target);
    }
    charm
}

/// P0 casts Mind Stone with `extra` more colorless mana floating; P1
/// answers with Theorix Charm's counter. Returns (stone, charm).
fn stone_then_counter(state: &mut GameState, extra: u8) -> (ObjectId, ObjectId) {
    let stone = put(state, P0, STONE, Zone::Hand);
    pool(state, P0, &[], 2 + extra);
    cast(state, stone);
    act(state, Action::Pass);
    let charm = cast_charm(state, P1, 0, Some(Target::Object(stone)));
    (stone, charm)
}

#[test]
fn theorix_charm_counters_a_noncreature_spell_unless_its_controller_pays_two() {
    for pay in [true, false] {
        let mut state = plains();
        let (stone, charm) = stone_then_counter(&mut state, 2);
        let Some(Decision::ChooseEffectBoolean { player: P0, .. }) = settle(&mut state) else {
            panic!("Mind Stone's controller may pay {{2}}");
        };
        act(&mut state, Action::ChooseEffectBoolean(pay));
        settled(&mut state);
        assert_eq!(zone(&state, charm), Zone::Graveyard);
        assert_eq!(
            zone(&state, stone),
            if pay {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        let floating = state.players[0].mana_pool[ManaColor::C.pool_index()];
        assert_eq!(floating, if pay { 0 } else { 2 });
    }
}

#[test]
fn theorix_charm_counters_outright_when_the_controller_cannot_pay() {
    let mut state = plains();
    let (stone, charm) = stone_then_counter(&mut state, 1);
    // One mana left: {2} can't be paid, so there is no offer.
    settled(&mut state);
    assert_eq!(zone(&state, stone), Zone::Graveyard);
    assert_eq!(zone(&state, charm), Zone::Graveyard);
}

#[test]
fn theorix_charm_cannot_counter_a_creature_spell() {
    let mut state = plains();
    let bear = put(&mut state, P1, ENDURANCE, Zone::Battlefield);
    let inspector = put(&mut state, P0, INSPECTOR, Zone::Hand);
    pool(&mut state, P0, &[ManaColor::W], 0);
    cast(&mut state, inspector);
    act(&mut state, Action::Pass);
    let charm = put(&mut state, P1, CHARM, Zone::Hand);
    pool(&mut state, P1, &[ManaColor::U, ManaColor::B], 0);
    cast(&mut state, charm);
    let Decision::ChooseSpellMode { legal_modes, .. } = next(&mut state) else {
        panic!("Theorix Charm chooses one mode");
    };
    assert_eq!(legal_modes, vec![1, 2], "no noncreature spell to counter");
    act(&mut state, Action::ChooseSpellMode(1));
    let Decision::ChooseTargets { legal_targets, .. } = next(&mut state) else {
        panic!("creature target");
    };
    assert_eq!(legal_targets, vec![Target::Object(bear)]);
}

#[test]
fn theorix_charm_gives_target_creature_minus_two_minus_two_until_end_of_turn() {
    let mut state = plains();
    let endurance = put(&mut state, P1, ENDURANCE, Zone::Battlefield);
    let charm = cast_charm(&mut state, P0, 1, Some(Target::Object(endurance)));
    settled(&mut state);
    assert_eq!(zone(&state, charm), Zone::Graveyard);
    assert_eq!(power_toughness(&state, endurance), (1, 2));
    to_next_turn(&mut state);
    assert_eq!(zone(&state, endurance), Zone::Battlefield);
    assert_eq!(power_toughness(&state, endurance), (3, 4));
}

#[test]
fn theorix_charm_minus_two_kills_a_creature_with_two_toughness() {
    let mut state = plains();
    let mine = put(&mut state, P0, INSPECTOR, Zone::Battlefield);
    cast_charm(&mut state, P0, 1, Some(Target::Object(mine)));
    settled(&mut state);
    assert_eq!(zone(&state, mine), Zone::Graveyard);
}

#[test]
fn theorix_charm_mills_three_cards_then_draws_one() {
    let mut state = plains();
    // A creature to target makes this a choice of two legal modes.
    put(&mut state, P1, ENDURANCE, Zone::Battlefield);
    // Top of the library first: three milled, then the drawn card.
    let drawn = put(&mut state, P0, INSPECTOR, Zone::Library);
    let milled = [
        put(&mut state, P0, STONE, Zone::Library),
        put(&mut state, P0, ENDURANCE, Zone::Library),
        put(&mut state, P0, STORIES, Zone::Library),
    ];
    let charm = cast_charm(&mut state, P0, 2, None);
    resolve_all(&mut state);
    for card in milled {
        assert_eq!(zone(&state, card), Zone::Graveyard);
    }
    assert_eq!(zone(&state, drawn), Zone::Hand);
    assert_eq!(state.players[0].hand, vec![drawn]);
    assert_eq!(state.players[0].library.len(), 20);
    assert_eq!(zone(&state, charm), Zone::Graveyard);
    assert_eq!(
        state.players[1].graveyard.len(),
        0,
        "only its controller mills"
    );
}

// ---- Winternight Stories: the spell -------------------------------------------

/// Casts Winternight Stories from P0's hand for {2}{U}.
fn cast_stories_from_hand(state: &mut GameState) -> ObjectId {
    let stories = put(state, P0, STORIES, Zone::Hand);
    pool(state, P0, &[ManaColor::U], 2);
    cast(state, stories);
    stories
}

#[test]
fn winternight_stories_discards_a_creature_card_instead_of_two() {
    let mut state = plains();
    let inspector = put(&mut state, P0, INSPECTOR, Zone::Hand);
    let stone = put(&mut state, P0, STONE, Zone::Hand);
    // A creature on the battlefield: a cast from hand has no harmonize tap.
    let endurance = put(&mut state, P0, ENDURANCE, Zone::Battlefield);
    let stories = cast_stories_from_hand(&mut state);
    let Some(Decision::ChooseEffectTargets {
        player: P0,
        legal_targets,
        min_targets: 0,
        max_targets: 1,
        can_finish: true,
        ..
    }) = settle(&mut state)
    else {
        panic!("may discard a creature card");
    };
    assert_eq!(state.players[0].hand.len(), 5, "drew three first");
    assert_eq!(legal_targets, vec![Target::Object(inspector)]);
    act(
        &mut state,
        Action::ChooseEffectTarget(Target::Object(inspector)),
    );
    settled(&mut state);
    assert_eq!(zone(&state, inspector), Zone::Graveyard);
    assert_eq!(zone(&state, stone), Zone::Hand);
    assert_eq!(state.players[0].hand.len(), 4);
    assert_eq!(state.players[0].library.len(), 17);
    assert_eq!(zone(&state, stories), Zone::Graveyard, "cast from hand");
    assert!(!state.objects.get(endurance).tapped);
}

#[test]
fn winternight_stories_declining_the_creature_discards_two_cards() {
    let mut state = plains();
    let inspector = put(&mut state, P0, INSPECTOR, Zone::Hand);
    let stone = put(&mut state, P0, STONE, Zone::Hand);
    cast_stories_from_hand(&mut state);
    let Some(Decision::ChooseEffectTargets { .. }) = settle(&mut state) else {
        panic!("may discard a creature card");
    };
    act(&mut state, Action::FinishEffectSelection);
    let Some(Decision::Discard {
        player: P0,
        count: 2,
        choices,
    }) = settle(&mut state)
    else {
        panic!("discard two");
    };
    // Any two cards, a creature card included.
    assert!(choices.contains(&inspector) && choices.contains(&stone));
    assert_eq!(choices.len(), 5);
    act(&mut state, Action::Discard(vec![inspector, stone]));
    settled(&mut state);
    assert_eq!(zone(&state, inspector), Zone::Graveyard);
    assert_eq!(zone(&state, stone), Zone::Graveyard);
    assert_eq!(state.players[0].hand.len(), 3);
}

#[test]
fn winternight_stories_without_a_creature_card_discards_two_cards() {
    let mut state = plains();
    let stone = put(&mut state, P0, STONE, Zone::Hand);
    // A creature card in the graveyard or on the battlefield doesn't count.
    put(&mut state, P0, INSPECTOR, Zone::Graveyard);
    put(&mut state, P0, ENDURANCE, Zone::Battlefield);
    cast_stories_from_hand(&mut state);
    let Some(Decision::Discard {
        player: P0,
        count: 2,
        choices,
    }) = settle(&mut state)
    else {
        panic!("discard two at once");
    };
    assert_eq!(choices.len(), 4);
    assert!(choices.contains(&stone));
    act(
        &mut state,
        Action::Discard(choices.into_iter().take(2).collect()),
    );
    settled(&mut state);
    assert_eq!(state.players[0].hand.len(), 2);
}

#[test]
fn winternight_stories_drawing_a_creature_card_offers_it() {
    let mut state = plains();
    let drawn = put(&mut state, P0, INSPECTOR, Zone::Library);
    cast_stories_from_hand(&mut state);
    let Some(Decision::ChooseEffectTargets { legal_targets, .. }) = settle(&mut state) else {
        panic!("may discard the drawn creature card");
    };
    assert_eq!(legal_targets, vec![Target::Object(drawn)]);
    act(
        &mut state,
        Action::ChooseEffectTarget(Target::Object(drawn)),
    );
    settled(&mut state);
    assert_eq!(zone(&state, drawn), Zone::Graveyard);
    assert_eq!(state.players[0].hand.len(), 2);
}

// ---- Winternight Stories: harmonize --------------------------------------------

#[test]
fn harmonize_casts_from_the_graveyard_for_four_and_blue_then_exiles_it() {
    let mut state = plains();
    let stories = put(&mut state, P0, STORIES, Zone::Graveyard);
    // Its mana cost ({2}{U}) doesn't cast it from the graveyard.
    pool(&mut state, P0, &[ManaColor::U], 3);
    assert!(!castable(&mut state, stories));
    empty_pool(&mut state, P0);
    pool(&mut state, P0, &[ManaColor::U], 4);
    cast(&mut state, stories);
    let Some(Decision::Discard {
        count: 2, choices, ..
    }) = settle(&mut state)
    else {
        panic!("drew three, discards two");
    };
    act(
        &mut state,
        Action::Discard(choices.into_iter().take(2).collect()),
    );
    settled(&mut state);
    assert_eq!(zone(&state, stories), Zone::Exile, "harmonize exiles it");
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    assert_eq!(state.players[0].hand.len(), 1);
    assert!(!castable(&mut state, stories));
}

#[test]
fn harmonize_is_not_offered_from_the_hand() {
    let mut state = plains();
    let stories = put(&mut state, P0, STORIES, Zone::Hand);
    put(&mut state, P0, AKROMA, Zone::Battlefield);
    // Tapping Akroma would pay all but {U}, but only from the graveyard.
    pool(&mut state, P0, &[ManaColor::U], 1);
    assert!(!castable(&mut state, stories));
}

/// Casts Winternight Stories from P0's graveyard; the harmonize tap choice
/// must offer exactly `offered`, and `can_skip` whether mana alone pays.
/// Taps `tap` (or none); the cost is paid by the time P0 has priority.
fn harmonize(
    state: &mut GameState,
    stories: ObjectId,
    offered: &[ObjectId],
    can_skip: bool,
    tap: Option<ObjectId>,
) {
    cast(state, stories);
    let Decision::ChooseEffectTargets {
        player: P0,
        legal_targets,
        min_targets: 0,
        max_targets: 1,
        can_finish,
        ..
    } = next(state)
    else {
        panic!("harmonize may tap a creature");
    };
    let offered = offered
        .iter()
        .map(|&object| Target::Object(object))
        .collect::<Vec<_>>();
    assert_eq!(legal_targets, offered);
    assert_eq!(can_finish, can_skip);
    act(
        state,
        match tap {
            Some(creature) => Action::ChooseEffectTarget(Target::Object(creature)),
            None => Action::FinishEffectSelection,
        },
    );
    // The driver pays the cost on the next advance.
    priority(state);
    assert!(state.stack.iter().any(|item| item.source == stories));
}

/// Discards the first two cards offered and settles.
fn discard_two(state: &mut GameState) {
    let Some(Decision::Discard {
        count: 2, choices, ..
    }) = settle(state)
    else {
        panic!("discard two");
    };
    act(
        state,
        Action::Discard(choices.into_iter().take(2).collect()),
    );
    settled(state);
}

#[test]
fn harmonize_taps_a_creature_to_reduce_the_cost_by_its_power() {
    let mut state = plains();
    let stories = put(&mut state, P0, STORIES, Zone::Graveyard);
    let endurance = put(&mut state, P0, ENDURANCE, Zone::Battlefield);
    // Not a {T} ability: a creature that just arrived may be tapped.
    state.objects.get_mut(endurance).summoning_sick = true;
    let theirs = put(&mut state, P1, AKROMA, Zone::Battlefield);
    // Power 3 leaves {1}{U}; {U} alone is not enough.
    pool(&mut state, P0, &[ManaColor::U], 0);
    assert!(!castable(&mut state, stories));
    pool(&mut state, P0, &[], 1);
    harmonize(&mut state, stories, &[endurance], false, Some(endurance));
    assert!(state.objects.get(endurance).tapped);
    assert!(!state.objects.get(theirs).tapped);
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    discard_two(&mut state);
    assert_eq!(zone(&state, stories), Zone::Exile);
}

#[test]
fn harmonize_reduces_only_generic_mana() {
    let mut state = plains();
    let stories = put(&mut state, P0, STORIES, Zone::Graveyard);
    let akroma = put(&mut state, P0, AKROMA, Zone::Battlefield);
    // Power 6 removes the {4}, never the {U}.
    pool(&mut state, P0, &[], 5);
    assert!(!castable(&mut state, stories));
    empty_pool(&mut state, P0);
    pool(&mut state, P0, &[ManaColor::U], 0);
    harmonize(&mut state, stories, &[akroma], false, Some(akroma));
    assert!(state.objects.get(akroma).tapped);
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    discard_two(&mut state);
    assert_eq!(zone(&state, stories), Zone::Exile);
}

#[test]
fn harmonize_tapping_a_creature_without_power_reduces_nothing() {
    let mut state = plains();
    let stories = put(&mut state, P0, STORIES, Zone::Graveyard);
    let enchantress = put(&mut state, P0, ENCHANTRESS, Zone::Battlefield);
    pool(&mut state, P0, &[ManaColor::U], 3);
    assert!(!castable(&mut state, stories));
    pool(&mut state, P0, &[], 1);
    // Tapping it is legal, but the full {4}{U} is still paid.
    harmonize(&mut state, stories, &[enchantress], true, Some(enchantress));
    assert!(state.objects.get(enchantress).tapped);
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    discard_two(&mut state);
    assert_eq!(zone(&state, stories), Zone::Exile);
}

#[test]
fn harmonize_may_tap_no_creature() {
    let mut state = plains();
    let stories = put(&mut state, P0, STORIES, Zone::Graveyard);
    let endurance = put(&mut state, P0, ENDURANCE, Zone::Battlefield);
    let tapped = put(&mut state, P0, AKROMA, Zone::Battlefield);
    state.objects.get_mut(tapped).tapped = true;
    pool(&mut state, P0, &[ManaColor::U], 4);
    // Only an untapped creature may be tapped.
    harmonize(&mut state, stories, &[endurance], true, None);
    assert!(!state.objects.get(endurance).tapped);
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    discard_two(&mut state);
    assert_eq!(zone(&state, stories), Zone::Exile);
}

#[test]
fn harmonize_tapped_creature_is_not_also_a_mana_source() {
    let mut state = plains();
    let stories = put(&mut state, P0, STORIES, Zone::Graveyard);
    let elves = put(&mut state, P0, ELVES, Zone::Battlefield);
    // Three floating mana: tapping the Elves leaves {3}{U}, and without the
    // tap the Elves' {G} makes four of {4}{U}. Neither pays.
    pool(&mut state, P0, &[ManaColor::U], 2);
    assert!(!castable(&mut state, stories));
    // Four floating mana: either way pays now.
    pool(&mut state, P0, &[], 1);
    harmonize(&mut state, stories, &[elves], true, Some(elves));
    assert!(state.objects.get(elves).tapped);
    assert_eq!(state.players[0].mana_pool, [0; 6]);
    discard_two(&mut state);
    assert_eq!(zone(&state, stories), Zone::Exile);
}

#[test]
fn harmonized_spell_that_is_countered_is_exiled() {
    let mut state = plains();
    let stories = put(&mut state, P0, STORIES, Zone::Graveyard);
    pool(&mut state, P0, &[ManaColor::U], 4);
    cast(&mut state, stories);
    act(&mut state, Action::Pass);
    let charm = cast_charm(&mut state, P1, 0, Some(Target::Object(stories)));
    // No mana left to pay {2}.
    settled(&mut state);
    assert_eq!(zone(&state, charm), Zone::Graveyard);
    assert_eq!(zone(&state, stories), Zone::Exile, "exiled, not graveyard");
    assert!(state.players[0].hand.is_empty());
}

// ---- Deceit --------------------------------------------------------------------------

const UB: Pip = Pip::Hybrid(ManaColor::U, ManaColor::B);

#[test]
fn deceit_is_full_with_its_printed_characteristics() {
    let def = &CARD_DEFS[usize::from(id(DECEIT))];
    assert_eq!(def.capability, CardCapability::Full);
    assert!(def.is_executable() && def.has_full_support());
    assert_eq!(def.types, &[CardType::Creature]);
    assert_eq!(def.subtypes, &[Subtype::Elemental, Subtype::Incarnation]);
    assert_eq!((def.power, def.toughness), (Some(5), Some(5)));
    assert_eq!(def.mana_value, 6);
    assert_eq!(def.cost.generic, 4);
    assert_eq!(def.cost.pips, &[UB, UB]);
    // Evoke {U/B}{U/B}.
    let evoke = def.alt_cost.as_ref().expect("evoke");
    assert_eq!(evoke.condition, AltCostCondition::Always);
    let [CostComponent::Mana(cost)] = evoke.components else {
        panic!("evoke is a mana cost: {:?}", evoke.components);
    };
    assert_eq!((cost.generic, cost.x_count), (0, 0));
    assert_eq!(cost.pips, &[UB, UB]);
}

/// Casts Deceit from P0's hand with this floating mana, for its evoke cost
/// when `evoke`. Returns Deceit and whether both casting modes were offered.
fn cast_deceit(
    state: &mut GameState,
    colored: &[ManaColor],
    colorless: u8,
    evoke: bool,
) -> (ObjectId, bool) {
    let deceit = put(state, P0, DECEIT, Zone::Hand);
    pool(state, P0, colored, colorless);
    cast(state, deceit);
    let mut offered = false;
    if let Decision::ChooseCastMode { options, .. } = next(state) {
        assert_eq!(options.len(), 2, "{options:?}");
        assert!(options.contains(&CastMode::Normal) && options.contains(&CastMode::Alternative));
        offered = true;
        let mode = if evoke {
            CastMode::Alternative
        } else {
            CastMode::Normal
        };
        act(state, Action::ChooseCastMode(mode));
    }
    (deceit, offered)
}

/// How Deceit's controller answers its triggers.
#[derive(Clone, Copy, Default)]
struct DeceitPlan {
    /// Order the evoke sacrifice to resolve before the other trigger.
    sacrifice_first: bool,
    /// The bounce trigger's target; `None` chooses no target.
    bounce: Option<ObjectId>,
    /// The nonland card to choose from the revealed hand.
    discard: Option<ObjectId>,
    /// Return once Deceit's triggers are on the stack, before any resolves.
    stop_on_stack: bool,
}

/// What Deceit's triggers offered.
#[derive(Debug, Default)]
struct DeceitRun {
    /// The bounce trigger's legal targets and whether it may take none.
    bounce: Option<(Vec<Target>, bool)>,
    /// The discard trigger's legal targets.
    opponent: Option<Vec<Target>>,
    /// The revealed hand's cards offered to Deceit's controller.
    discard: Option<Vec<Target>>,
    /// Whether two or more triggers had to be ordered.
    ordered: bool,
}

/// Resolves Deceit and its enters triggers following `plan`.
fn run_deceit(state: &mut GameState, deceit: ObjectId, plan: DeceitPlan) -> DeceitRun {
    let mut run = DeceitRun::default();
    for _ in 0..200 {
        match next(state) {
            Decision::OrderTriggers { player, pending } => {
                assert_eq!(player, P0);
                run.ordered = true;
                // Triggers are put on the stack in this order, so the last
                // resolves first.
                let sacrifice = popular_w16_v1::evoke_sacrifice();
                let mut order: Vec<usize> = (0..pending.len()).collect();
                order.sort_by_key(|&i| (pending[i].effect == sacrifice) == plan.sacrifice_first);
                act(state, Action::OrderTriggers(order));
            }
            Decision::ChooseTargets {
                player,
                legal_targets,
                can_finish,
                ..
            } => {
                assert_eq!(player, P0);
                if legal_targets.iter().any(|t| matches!(t, Target::Player(_))) {
                    run.opponent = Some(legal_targets);
                    act(state, Action::ChooseTarget(Target::Player(P1)));
                } else {
                    run.bounce = Some((legal_targets, can_finish));
                    match plan.bounce {
                        Some(target) => act(state, Action::ChooseTarget(Target::Object(target))),
                        None => act(state, Action::FinishEffectSelection),
                    }
                }
            }
            Decision::ChooseEffectTargets {
                player,
                legal_targets,
                ..
            } => {
                assert_eq!(player, P0, "Deceit's controller chooses the card");
                run.discard = Some(legal_targets);
                let card = plan.discard.expect("a card to choose");
                act(state, Action::ChooseEffectTarget(Target::Object(card)));
            }
            Decision::CastSpellOrPass { .. }
                if state.stack.is_empty() && state.engine.pending_triggers.is_empty() =>
            {
                return run
            }
            Decision::CastSpellOrPass { .. }
                if plan.stop_on_stack
                    && zone(state, deceit) == Zone::Battlefield
                    && state.engine.pending_triggers.is_empty() =>
            {
                return run
            }
            Decision::CastSpellOrPass { .. } => act(state, Action::Pass),
            other => panic!("unexpected choice: {other:?}"),
        }
    }
    panic!("Deceit did not resolve");
}

/// P1's 3/4 creature and land, and P0's own artifact.
fn deceit_board(state: &mut GameState) -> (ObjectId, ObjectId, ObjectId) {
    let endurance = put(state, P1, ENDURANCE, Zone::Battlefield);
    let land = put(state, P1, "Plains", Zone::Battlefield);
    let stone = put(state, P0, STONE, Zone::Battlefield);
    (endurance, land, stone)
}

#[test]
fn deceit_cast_with_two_blue_returns_another_nonland_permanent_to_its_owners_hand() {
    let mut state = plains();
    let (endurance, land, stone) = deceit_board(&mut state);
    let (deceit, offered) = cast_deceit(&mut state, &[ManaColor::U, ManaColor::U], 4, false);
    assert!(offered, "evoke is offered beside the printed cost");
    let run = run_deceit(
        &mut state,
        deceit,
        DeceitPlan {
            bounce: Some(endurance),
            ..Default::default()
        },
    );
    let (targets, can_finish) = run.bounce.expect("the {U}{U} trigger");
    assert!(can_finish, "up to one");
    assert!(targets.contains(&Target::Object(endurance)));
    assert!(targets.contains(&Target::Object(stone)), "any controller's");
    assert!(
        !targets.contains(&Target::Object(deceit)),
        "another permanent"
    );
    assert!(
        !targets.contains(&Target::Object(land)),
        "a nonland permanent"
    );
    assert!(run.opponent.is_none(), "{{B}}{{B}} was not spent");
    assert!(!run.ordered, "one trigger, and no evoke sacrifice");
    assert_eq!(zone(&state, endurance), Zone::Hand);
    assert!(state.players[1].hand.contains(&endurance));
    assert_eq!(zone(&state, deceit), Zone::Battlefield);
    assert_eq!(zone(&state, stone), Zone::Battlefield);
}

#[test]
fn deceit_cast_with_two_black_makes_the_opponent_discard_a_nonland_card_of_your_choice() {
    let mut state = plains();
    let (endurance, _, _) = deceit_board(&mut state);
    let land = put(&mut state, P1, "Plains", Zone::Hand);
    let stone = put(&mut state, P1, STONE, Zone::Hand);
    let inspector = put(&mut state, P1, INSPECTOR, Zone::Hand);
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::B, ManaColor::B], 4, false);
    let run = run_deceit(
        &mut state,
        deceit,
        DeceitPlan {
            discard: Some(inspector),
            ..Default::default()
        },
    );
    assert_eq!(
        run.opponent,
        Some(vec![Target::Player(P1)]),
        "target opponent"
    );
    let offered = run.discard.expect("a nonland card is chosen");
    assert_eq!(offered.len(), 2, "{offered:?}");
    assert!(
        offered.contains(&Target::Object(stone)) && offered.contains(&Target::Object(inspector))
    );
    assert!(run.bounce.is_none(), "{{U}}{{U}} was not spent");
    assert_eq!(zone(&state, inspector), Zone::Graveyard);
    assert!(state.players[1].graveyard.contains(&inspector));
    assert_eq!(state.players[1].hand, vec![land, stone]);
    assert_eq!(zone(&state, endurance), Zone::Battlefield);
    assert_eq!(zone(&state, deceit), Zone::Battlefield);
}

/// Only two hybrid pips exist, so both triggers prove the mana spent on the
/// generic part counts too.
#[test]
fn deceit_counts_every_blue_and_black_mana_spent_to_cast_it() {
    let mut state = plains();
    let (endurance, _, _) = deceit_board(&mut state);
    let inspector = put(&mut state, P1, INSPECTOR, Zone::Hand);
    let (deceit, _) = cast_deceit(
        &mut state,
        &[ManaColor::U, ManaColor::U, ManaColor::B, ManaColor::B],
        2,
        false,
    );
    let run = run_deceit(
        &mut state,
        deceit,
        DeceitPlan {
            bounce: Some(endurance),
            discard: Some(inspector),
            ..Default::default()
        },
    );
    assert!(run.ordered, "both triggers");
    assert!(run.bounce.is_some() && run.opponent.is_some());
    assert_eq!(zone(&state, endurance), Zone::Hand);
    assert_eq!(zone(&state, inspector), Zone::Graveyard);
    assert_eq!(zone(&state, deceit), Zone::Battlefield);
}

#[test]
fn deceit_with_one_blue_and_one_black_spent_has_no_enters_trigger() {
    let mut state = plains();
    let (endurance, _, _) = deceit_board(&mut state);
    let inspector = put(&mut state, P1, INSPECTOR, Zone::Hand);
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::U, ManaColor::B], 4, false);
    settled(&mut state);
    assert_eq!(zone(&state, deceit), Zone::Battlefield);
    assert_eq!(zone(&state, endurance), Zone::Battlefield);
    assert_eq!(zone(&state, inspector), Zone::Hand);
}

#[test]
fn deceit_evoke_needs_blue_or_black_mana() {
    let mut state = plains();
    let deceit = put(&mut state, P0, DECEIT, Zone::Hand);
    pool(&mut state, P0, &[], 2);
    assert!(!castable(&mut state, deceit));
    pool(&mut state, P0, &[ManaColor::U], 0);
    assert!(
        !castable(&mut state, deceit),
        "{{U/B}}{{U/B}} with one colored mana"
    );
    empty_pool(&mut state, P0);
    pool(&mut state, P0, &[ManaColor::U, ManaColor::B], 0);
    assert!(castable(&mut state, deceit));
}

#[test]
fn deceit_evoked_for_two_blue_returns_a_permanent_and_is_sacrificed() {
    let mut state = plains();
    let (endurance, _, _) = deceit_board(&mut state);
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::U, ManaColor::U], 0, true);
    let run = run_deceit(
        &mut state,
        deceit,
        DeceitPlan {
            bounce: Some(endurance),
            ..Default::default()
        },
    );
    assert!(run.ordered, "the bounce and the evoke sacrifice");
    assert!(run.opponent.is_none());
    assert_eq!(zone(&state, endurance), Zone::Hand);
    assert_eq!(zone(&state, deceit), Zone::Graveyard);
    assert!(state.players[0].graveyard.contains(&deceit));
}

#[test]
fn deceit_evoked_for_two_black_makes_the_opponent_discard_and_is_sacrificed() {
    let mut state = plains();
    let stone = put(&mut state, P1, STONE, Zone::Hand);
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::B, ManaColor::B], 0, true);
    let run = run_deceit(
        &mut state,
        deceit,
        DeceitPlan {
            discard: Some(stone),
            ..Default::default()
        },
    );
    assert!(run.ordered);
    assert!(run.bounce.is_none());
    assert_eq!(run.discard, Some(vec![Target::Object(stone)]));
    assert_eq!(zone(&state, stone), Zone::Graveyard);
    assert_eq!(zone(&state, deceit), Zone::Graveyard);
}

#[test]
fn deceit_evoked_for_blue_and_black_is_only_sacrificed() {
    let mut state = plains();
    let (endurance, _, _) = deceit_board(&mut state);
    let inspector = put(&mut state, P1, INSPECTOR, Zone::Hand);
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::U, ManaColor::B], 0, true);
    settled(&mut state);
    assert_eq!(zone(&state, deceit), Zone::Graveyard);
    assert_eq!(zone(&state, endurance), Zone::Battlefield);
    assert_eq!(zone(&state, inspector), Zone::Hand);
}

/// The intervening-if is about the cast, so it still holds when the trigger
/// resolves after the evoked Deceit is gone.
#[test]
fn deceit_sacrificed_first_still_returns_its_target() {
    let mut state = plains();
    let (endurance, _, _) = deceit_board(&mut state);
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::U, ManaColor::U], 0, true);
    let run = run_deceit(
        &mut state,
        deceit,
        DeceitPlan {
            sacrifice_first: true,
            bounce: Some(endurance),
            stop_on_stack: true,
            ..Default::default()
        },
    );
    assert!(run.ordered);
    assert_eq!(state.stack.len(), 2);
    // Both players pass: the sacrifice, on top, resolves first.
    act(&mut state, Action::Pass);
    act(&mut state, Action::Pass);
    let _ = next(&mut state);
    assert_eq!(state.stack.len(), 1);
    assert_eq!(zone(&state, deceit), Zone::Graveyard);
    assert_eq!(zone(&state, endurance), Zone::Battlefield);
    settled(&mut state);
    assert_eq!(zone(&state, endurance), Zone::Hand);
}

#[test]
fn deceit_may_return_no_permanent() {
    let mut state = plains();
    let (endurance, _, stone) = deceit_board(&mut state);
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::U, ManaColor::U], 4, false);
    let run = run_deceit(&mut state, deceit, DeceitPlan::default());
    assert!(run.bounce.is_some_and(|(_, can_finish)| can_finish));
    assert_eq!(zone(&state, endurance), Zone::Battlefield);
    assert_eq!(zone(&state, stone), Zone::Battlefield);
    assert_eq!(zone(&state, deceit), Zone::Battlefield);
    assert!(state.players[0].hand.is_empty() && state.players[1].hand.is_empty());
}

#[test]
fn deceit_returns_a_permanent_to_its_owners_hand_not_its_controllers() {
    let mut state = plains();
    // P0 controls P1's Mind Stone.
    let stone = put(&mut state, P1, STONE, Zone::Battlefield);
    state.players[1].battlefield.retain(|&id| id != stone);
    state.players[0].battlefield.push(stone);
    state.objects.get_mut(stone).controller = P0;
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::U, ManaColor::U], 4, false);
    run_deceit(
        &mut state,
        deceit,
        DeceitPlan {
            bounce: Some(stone),
            ..Default::default()
        },
    );
    assert_eq!(zone(&state, stone), Zone::Hand);
    assert!(state.players[1].hand.contains(&stone));
    assert!(!state.players[0].hand.contains(&stone));
}

#[test]
fn deceit_returns_nothing_when_its_target_has_left() {
    let mut state = plains();
    let (endurance, _, stone) = deceit_board(&mut state);
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::U, ManaColor::U], 4, false);
    run_deceit(
        &mut state,
        deceit,
        DeceitPlan {
            bounce: Some(endurance),
            stop_on_stack: true,
            ..Default::default()
        },
    );
    assert_eq!(state.stack.len(), 1, "the bounce trigger");
    event::propose_and_commit(
        &mut state,
        ProposedEvent::zone_change(endurance, Zone::Exile),
    );
    settled(&mut state);
    assert_eq!(zone(&state, endurance), Zone::Exile);
    assert_eq!(zone(&state, stone), Zone::Battlefield);
    assert_eq!(zone(&state, deceit), Zone::Battlefield);
}

#[test]
fn deceit_reveals_a_hand_without_nonland_cards_and_discards_nothing() {
    let mut state = plains();
    let plains_card = put(&mut state, P1, "Plains", Zone::Hand);
    let island = put(&mut state, P1, "Island", Zone::Hand);
    let (deceit, _) = cast_deceit(&mut state, &[ManaColor::B, ManaColor::B], 4, false);
    let run = run_deceit(&mut state, deceit, DeceitPlan::default());
    assert!(run.opponent.is_some(), "the trigger still targets");
    assert!(run.discard.is_none(), "no nonland card to choose");
    assert_eq!(state.players[1].hand, vec![plains_card, island]);
    assert!(state.players[1].graveyard.is_empty());
}

/// Reanimated, Deceit was not cast: no mana was spent and its evoke cost was
/// not paid.
#[test]
fn deceit_put_onto_the_battlefield_without_being_cast_triggers_nothing() {
    let mut state = plains();
    let (endurance, _, _) = deceit_board(&mut state);
    let inspector = put(&mut state, P1, INSPECTOR, Zone::Hand);
    let deceit = put(&mut state, P0, DECEIT, Zone::Graveyard);
    event::propose_and_commit(
        &mut state,
        ProposedEvent::zone_change(deceit, Zone::Battlefield),
    );
    settled(&mut state);
    assert_eq!(zone(&state, deceit), Zone::Battlefield);
    assert_eq!(zone(&state, endurance), Zone::Battlefield);
    assert_eq!(zone(&state, inspector), Zone::Hand);
}
