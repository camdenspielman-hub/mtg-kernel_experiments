//! Rules tests for the December 2026 Standard top-10 lane w13:
//! Azorius and Boros Momo, and Torch the Tower.
#![cfg(feature = "popular-202612-fixtures")]

use mtg_kernel::card_def::{
    card_id_by_name, CardCapability, CardDef, CardType, ManaAbilityConditionDef,
    ManaAbilityCostDef, OptionalAdditionalCostDef, TargetSpec, CARD_DEFS,
};
use mtg_kernel::engine::{self, Action, Decision};
use mtg_kernel::event::{self, ProposedEvent};
use mtg_kernel::ids::{ObjectId, PlayerId};
use mtg_kernel::mana::ManaColor::{self, B, C, G, R, U, W};
use mtg_kernel::state::{GameObject, GameState, ObjectStateV4, Step, Target, Zone};

const CARDS: &[&str] = &[
    "Daydream",
    "Gleaming Bastion",
    "Momo, Friendly Flier",
    "Nurturing Pixie",
    "Springleaf Drum",
    "Starfield Shepherd",
    "Steamcore Scholar",
    "The Naked Time",
    "Torch the Tower",
    "Authority of the Consuls",
    "Sunspine Lynx",
    "Pyrrhic Strike",
];

const P0: PlayerId = PlayerId::P0;
const P1: PlayerId = PlayerId::P1;

const DAYDREAM: &str = "Daydream";
const BASTION: &str = "Gleaming Bastion";
const DRUM: &str = "Springleaf Drum";
const TORCH: &str = "Torch the Tower";

#[test]
fn w13_cards_are_registered() {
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

fn def(name: &str) -> &'static CardDef {
    &CARD_DEFS[id(name) as usize]
}

fn game(library: &[&str]) -> GameState {
    let ids: Vec<u16> = library.iter().map(|name| id(name)).collect();
    let mut state = GameState::new_from_libraries(
        &ids,
        &ids,
        |id| CARD_DEFS[id as usize].object_name.into(),
        0x5046_0000_0000 + 0x3313,
    );
    state.active_player = P0;
    state.priority_player = P0;
    state.step = Step::Main1;
    state
}

fn plains() -> GameState {
    game(&["Plains"; 30])
}

fn mountains() -> GameState {
    game(&["Mountain"; 30])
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

/// A token `name` on `player`'s battlefield.
fn put_token(state: &mut GameState, player: PlayerId, name: &str) -> ObjectId {
    let token = put(state, player, name, Zone::Battlefield);
    state.objects.get_mut(token).v4.is_token = true;
    token
}

/// Moves `object` through the event pipeline (a real zone change).
fn move_to(state: &mut GameState, object: ObjectId, to: Zone) {
    event::propose_and_commit(state, ProposedEvent::zone_change(object, to));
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

fn empty_pool(state: &GameState, player: PlayerId) -> bool {
    state.players[player.index()]
        .mana_pool
        .iter()
        .all(|&amount| amount == 0)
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

fn priority(state: &mut GameState) -> Decision {
    let decision = next(state);
    assert!(
        matches!(decision, Decision::CastSpellOrPass { .. }),
        "expected priority, got {decision:?}"
    );
    decision
}

fn castable(state: &mut GameState, spell: ObjectId) -> bool {
    match priority(state) {
        Decision::CastSpellOrPass {
            castable_spells, ..
        } => castable_spells.contains(&spell),
        _ => unreachable!(),
    }
}

/// The legal targets casting `spell` offers (declining any bargain); the
/// cast is then abandoned.
fn targets_offered(state: &GameState, spell: ObjectId) -> Vec<Target> {
    let mut probe = state.clone();
    assert!(castable(&mut probe, spell));
    act(&mut probe, Action::CastSpell(spell));
    loop {
        match next(&mut probe) {
            Decision::ChooseTargets { legal_targets, .. } => return legal_targets,
            Decision::ChooseEffectOption { source, .. } if source == spell => {
                act(&mut probe, Action::ChooseEffectOption(0))
            }
            other => panic!("expected targets, got {other:?}"),
        }
    }
}

/// Casts `spell` at `target` and stops with it on the stack.
fn cast(state: &mut GameState, spell: ObjectId, target: Target) {
    assert!(
        castable(state, spell),
        "{} not castable",
        state.objects.get(spell).name
    );
    act(state, Action::CastSpell(spell));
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
    priority(state);
    assert_eq!(state.stack.last().map(|item| item.source), Some(spell));
}

/// Plays `name` from P0's hand as the turn's land drop.
fn play(state: &mut GameState, name: &str) -> ObjectId {
    let land = put(state, P0, name, Zone::Hand);
    priority(state);
    engine::step(state, Action::PlayLand(land)).unwrap();
    assert_eq!(zone(state, land), Zone::Battlefield);
    land
}

fn advance_to(state: &mut GameState, player: PlayerId, step: Step) {
    for _ in 0..300 {
        let decision = engine::advance_until_decision(state);
        if state.active_player == player && state.step == step {
            return;
        }
        let action = match decision {
            Decision::CastSpellOrPass { .. } => Action::Pass,
            Decision::DeclareAttackers { .. } => Action::DeclareAttackers(vec![]),
            Decision::DeclareBlockers { .. } => Action::DeclareBlockers(vec![]),
            Decision::Discard { count, choices, .. } => {
                Action::Discard(choices.into_iter().take(count as usize).collect())
            }
            other => panic!("unexpected {other:?}"),
        };
        engine::step(state, action).unwrap();
    }
    panic!("did not reach {player:?} {step:?}");
}

/// P0 holds priority in the opponent's next first main phase.
fn to_opponents_main_phase(state: &mut GameState) {
    advance_to(state, P1, Step::Main1);
    engine::step(state, Action::Pass).unwrap();
    assert!(matches!(
        priority(state),
        Decision::CastSpellOrPass { player: P0, .. }
    ));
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
fn w13_batch_one_definitions_are_full() {
    for name in [DAYDREAM, BASTION, DRUM, TORCH] {
        assert_eq!(def(name).capability, CardCapability::Full, "{name}");
    }

    let daydream = def(DAYDREAM);
    assert_eq!(daydream.types, [CardType::Sorcery]);
    assert_eq!(daydream.target_spec, TargetSpec::ControlledCreature);
    assert!(daydream.flashback.is_some());

    let bastion = def(BASTION);
    assert!(bastion.is_land);
    assert_eq!(bastion.mana_ability_choices, [C]);
    assert_eq!(bastion.additional_mana_abilities.len(), 1);
    assert_eq!(bastion.additional_mana_abilities[0].colors, [W, U]);
    assert_eq!(
        bastion.additional_mana_ability_conditions,
        [Some(
            ManaAbilityConditionDef::SourceEnteredThisTurnOrControlsBasicLandV1
        )]
    );

    let drum = def(DRUM);
    assert_eq!(drum.types, [CardType::Artifact]);
    assert_eq!(
        drum.mana_ability_def.map(|ability| ability.cost),
        Some(ManaAbilityCostDef::TapSelfAndOtherUntappedControlledCreature)
    );
    assert_eq!(drum.mana_ability_choices, [W, U, B, R, G]);
    // The planner can't use it on its own: the creature to tap is a choice.
    assert!(!drum.is_automatic_payment_mana_source());

    let torch = def(TORCH);
    assert_eq!(torch.types, [CardType::Instant]);
    assert_eq!(torch.target_spec, TargetSpec::CreatureOrPlaneswalker);
    assert_eq!(
        torch.optional_additional_cost,
        Some(OptionalAdditionalCostDef::Bargain)
    );
}

// ---------------------------------------------------------------------------
// Gleaming Bastion
// ---------------------------------------------------------------------------

/// Taps `land` for each color on a clone: exactly `choices` succeed.
fn check_mana(state: &GameState, land: ObjectId, choices: &[ManaColor]) {
    for color in [W, U, B, R, G, C] {
        let mut probe = state.clone();
        priority(&mut probe);
        let action = if choices == [color] {
            Action::ActivateManaAbility(land)
        } else {
            Action::ActivateManaAbilityChoice(land, color)
        };
        let result = engine::step(&mut probe, action);
        assert_eq!(
            result.is_ok(),
            choices.contains(&color),
            "{color:?} {result:?}"
        );
        if result.is_ok() {
            assert!(probe.objects.get(land).tapped);
            let mut expected = state.players[0].mana_pool;
            expected[color.pool_index()] += 1;
            assert_eq!(probe.players[0].mana_pool, expected);
        }
    }
}

#[test]
fn gleaming_bastion_makes_white_or_blue_the_turn_it_enters() {
    let mut state = plains();
    // Neither an opponent's basic land nor a nonbasic land counts.
    put(&mut state, P1, "Island", Zone::Battlefield);
    put(&mut state, P0, "Underground Mortuary", Zone::Battlefield);
    let land = play(&mut state, BASTION);
    assert!(!state.objects.get(land).tapped, "it enters untapped");
    check_mana(&state, land, &[C, W, U]);
}

#[test]
fn gleaming_bastion_needs_a_basic_land_after_the_turn_it_entered() {
    let mut state = plains();
    put(&mut state, P1, "Island", Zone::Battlefield);
    put(&mut state, P0, "Underground Mortuary", Zone::Battlefield);
    let land = play(&mut state, BASTION);
    to_opponents_main_phase(&mut state);
    check_mana(&state, land, &[C]);
    let basic = put(&mut state, P0, "Plains", Zone::Battlefield);
    check_mana(&state, land, &[C, W, U]);
    move_to(&mut state, basic, Zone::Hand);
    check_mana(&state, land, &[C]);
}

// ---------------------------------------------------------------------------
// Springleaf Drum
// ---------------------------------------------------------------------------

#[test]
fn springleaf_drum_taps_itself_and_another_untapped_creature_for_any_color() {
    let mut state = plains();
    let drum = put(&mut state, P0, DRUM, Zone::Battlefield);
    // An artifact that just arrived can pay its own {T}.
    state.objects.get_mut(drum).summoning_sick = true;
    let first = put(&mut state, P0, "Thraben Inspector", Zone::Battlefield);
    // "Tap an untapped creature" is not that creature's {T}.
    state.objects.get_mut(first).summoning_sick = true;
    let second = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let tapped = put(&mut state, P0, "Elvish Mystic", Zone::Battlefield);
    state.objects.get_mut(tapped).tapped = true;
    let artifact = put(&mut state, P0, "Sol Ring", Zone::Battlefield);
    let opposing = put(&mut state, P1, "Thraben Inspector", Zone::Battlefield);
    priority(&mut state);

    // The creature must be named, and must be an untapped creature its
    // controller controls other than the Drum.
    assert!(engine::step(&mut state.clone(), Action::ActivateManaAbility(drum)).is_err());
    assert!(engine::step(
        &mut state.clone(),
        Action::ActivateManaAbilityChoice(drum, G)
    )
    .is_err());
    for bad in [drum, tapped, artifact, opposing] {
        assert!(
            engine::step(
                &mut state.clone(),
                Action::ActivateManaAbilityWithCostTarget(drum, G, bad)
            )
            .is_err(),
            "{}",
            state.objects.get(bad).name
        );
    }
    for color in [W, U, B, R, G] {
        let mut branch = state.clone();
        act(
            &mut branch,
            Action::ActivateManaAbilityWithCostTarget(drum, color, first),
        );
        assert_eq!(mana(&branch, P0, color), 1, "{color:?}");
        assert!(branch.objects.get(drum).tapped);
        assert!(branch.objects.get(first).tapped);
        assert!(!branch.objects.get(second).tapped);
        // A tapped Drum makes no more mana.
        assert!(engine::step(
            &mut branch.clone(),
            Action::ActivateManaAbilityWithCostTarget(drum, color, second)
        )
        .is_err());
    }
    assert!(!def(DRUM).has_type(CardType::Creature));
}

#[test]
fn springleaf_drum_without_an_untapped_creature_makes_no_mana() {
    let mut state = plains();
    let drum = put(&mut state, P0, DRUM, Zone::Battlefield);
    let creature = put(&mut state, P0, "Thraben Inspector", Zone::Battlefield);
    state.objects.get_mut(creature).tapped = true;
    priority(&mut state);
    for color in [W, U, B, R, G] {
        assert!(engine::step(
            &mut state.clone(),
            Action::ActivateManaAbilityWithCostTarget(drum, color, creature)
        )
        .is_err());
    }
    assert!(!state.objects.get(drum).tapped);
    assert!(empty_pool(&state, P0));
}

#[test]
fn springleaf_drum_mana_pays_for_a_spell() {
    let mut state = plains();
    let drum = put(&mut state, P0, DRUM, Zone::Battlefield);
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let target = put(&mut state, P1, "Gurmag Angler", Zone::Battlefield);
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    act(
        &mut state,
        Action::ActivateManaAbilityWithCostTarget(drum, R, elves),
    );
    assert_eq!(mana(&state, P0, R), 1);
    assert!(state.objects.get(elves).tapped);
    cast_torch(&mut state, torch, Target::Object(target), None);
    assert!(empty_pool(&state, P0));
    settled(&mut state);
    assert_eq!(state.objects.get(target).damage, 2);
}

// ---------------------------------------------------------------------------
// Daydream
// ---------------------------------------------------------------------------

#[test]
fn daydream_exiles_and_returns_a_creature_you_control_with_a_plus_one_counter() {
    let mut state = plains();
    let inspector = put(&mut state, P0, "Thraben Inspector", Zone::Battlefield);
    {
        let live = state.objects.get_mut(inspector);
        live.damage = 1;
        live.tapped = true;
    }
    let before = state.objects.get(inspector).zone_change_count;
    let daydream = put(&mut state, P0, DAYDREAM, Zone::Hand);
    pool(&mut state, P0, &[W], 0);
    cast(&mut state, daydream, Target::Object(inspector));
    settled(&mut state);

    let live = state.objects.get(inspector);
    assert_eq!(live.zone, Zone::Battlefield);
    assert_eq!(live.controller, P0);
    // Exiled, then returned: a new object, untapped and undamaged.
    assert_eq!(live.zone_change_count, before + 2);
    assert!(!live.tapped);
    assert_eq!(live.damage, 0);
    assert_eq!(plus_one_counters(&state, inspector), 1);
    assert_eq!(power_toughness(&state, inspector), (2, 3));
    // It entered again: its enter trigger investigated.
    assert_eq!(battlefield_named(&state, P0, "Clue Token").len(), 1);
    assert_eq!(zone(&state, daydream), Zone::Graveyard);
    assert!(empty_pool(&state, P0));
}

#[test]
fn daydream_targets_only_a_creature_you_control() {
    let mut state = plains();
    let mine = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let theirs = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let artifact = put(&mut state, P0, "Sol Ring", Zone::Battlefield);
    let land = put(&mut state, P0, "Plains", Zone::Battlefield);
    let daydream = put(&mut state, P0, DAYDREAM, Zone::Hand);
    pool(&mut state, P0, &[W], 0);
    let targets = targets_offered(&state, daydream);
    assert_eq!(targets, vec![Target::Object(mine)]);
    for other in [theirs, artifact, land] {
        assert!(!targets.contains(&Target::Object(other)));
    }
}

#[test]
fn daydream_returns_the_card_under_its_owners_control() {
    let mut state = plains();
    // P0 controls a creature P1 owns.
    let stolen = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    state.players[P1.index()]
        .battlefield
        .retain(|&id| id != stolen);
    state.players[P0.index()].battlefield.push(stolen);
    state.objects.get_mut(stolen).controller = P0;
    let daydream = put(&mut state, P0, DAYDREAM, Zone::Hand);
    pool(&mut state, P0, &[W], 0);
    cast(&mut state, daydream, Target::Object(stolen));
    settled(&mut state);
    let live = state.objects.get(stolen);
    assert_eq!(live.zone, Zone::Battlefield);
    assert_eq!(live.controller, P1);
    assert!(state.players[P1.index()].battlefield.contains(&stolen));
    assert!(!state.players[P0.index()].battlefield.contains(&stolen));
    assert_eq!(plus_one_counters(&state, stolen), 1);
    assert!(state.players[P0.index()].graveyard.contains(&daydream));
}

#[test]
fn daydream_counter_adds_to_the_counters_a_creature_enters_with() {
    // Mossborn Hydra enters with a +1/+1 counter of its own; it returns with
    // that one and Daydream's. The counters it had before are gone.
    let mut state = plains();
    let hydra = put(&mut state, P0, "Mossborn Hydra", Zone::Hand);
    move_to(&mut state, hydra, Zone::Battlefield);
    settled(&mut state);
    assert_eq!(plus_one_counters(&state, hydra), 1);
    state.objects.get_mut(hydra).counters.plus1_plus1 = 5;
    let daydream = put(&mut state, P0, DAYDREAM, Zone::Hand);
    pool(&mut state, P0, &[W], 0);
    cast(&mut state, daydream, Target::Object(hydra));
    settled(&mut state);
    assert_eq!(zone(&state, hydra), Zone::Battlefield);
    assert_eq!(plus_one_counters(&state, hydra), 2);
    assert_eq!(power_toughness(&state, hydra), (2, 2));

    // A Walking Ballista that was not cast enters with no counters of its
    // own: it returns as a 1/1 with Daydream's counter only.
    let mut state = plains();
    let ballista = put(&mut state, P0, "Walking Ballista", Zone::Battlefield);
    state.objects.get_mut(ballista).counters.plus1_plus1 = 3;
    let daydream = put(&mut state, P0, DAYDREAM, Zone::Hand);
    pool(&mut state, P0, &[W], 0);
    cast(&mut state, daydream, Target::Object(ballista));
    settled(&mut state);
    assert_eq!(zone(&state, ballista), Zone::Battlefield);
    assert_eq!(plus_one_counters(&state, ballista), 1);
    assert_eq!(power_toughness(&state, ballista), (1, 1));
}

#[test]
fn daydream_on_a_token_exiles_it_for_good() {
    let mut state = plains();
    let token = put_token(&mut state, P0, "Treefolk Token");
    let daydream = put(&mut state, P0, DAYDREAM, Zone::Hand);
    pool(&mut state, P0, &[W], 0);
    cast(&mut state, daydream, Target::Object(token));
    settled(&mut state);
    // A token in exile ceases to exist: it is not "that card".
    assert!(state
        .players
        .iter()
        .all(|player| !player.battlefield.contains(&token)));
    assert!(battlefield_named(&state, P0, "Treefolk Token").is_empty());
    assert_eq!(zone(&state, daydream), Zone::Graveyard);
}

#[test]
fn daydream_does_nothing_when_its_target_is_gone() {
    let mut state = plains();
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let daydream = put(&mut state, P0, DAYDREAM, Zone::Hand);
    pool(&mut state, P0, &[W], 0);
    cast(&mut state, daydream, Target::Object(elves));
    // In response, the creature returns to its owner's hand.
    move_to(&mut state, elves, Zone::Hand);
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Hand);
    assert_eq!(plus_one_counters(&state, elves), 0);
    assert_eq!(zone(&state, daydream), Zone::Graveyard);
}

#[test]
fn daydream_flashback_costs_two_and_white_from_the_graveyard_then_exiles_it() {
    let mut state = plains();
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let daydream = put(&mut state, P0, DAYDREAM, Zone::Graveyard);
    pool(&mut state, P0, &[W], 0);
    assert!(
        !castable(&mut state, daydream),
        "{{W}} does not pay flashback {{2}}{{W}}"
    );
    pool(&mut state, P0, &[], 2);
    assert!(castable(&mut state, daydream));
    cast(&mut state, daydream, Target::Object(elves));
    assert!(state.stack.last().is_some_and(|item| item.is_flashback));
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Battlefield);
    assert_eq!(plus_one_counters(&state, elves), 1);
    assert_eq!(power_toughness(&state, elves), (2, 2));
    // A flashback spell is exiled instead of going anywhere else.
    assert_eq!(zone(&state, daydream), Zone::Exile);
    assert!(empty_pool(&state, P0));
}

#[test]
fn daydream_flashback_needs_a_creature_you_control_to_target() {
    let mut state = plains();
    let daydream = put(&mut state, P0, DAYDREAM, Zone::Graveyard);
    put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    pool(&mut state, P0, &[W], 2);
    assert!(!castable(&mut state, daydream));
    put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    assert!(castable(&mut state, daydream));
}

// ---------------------------------------------------------------------------
// Torch the Tower
// ---------------------------------------------------------------------------

/// Casts Torch the Tower for P0 at `target`, bargaining `bargain` if given,
/// and stops with it on the stack.
fn cast_torch(state: &mut GameState, torch: ObjectId, target: Target, bargain: Option<ObjectId>) {
    assert!(castable(state, torch), "Torch the Tower not castable");
    act(state, Action::CastSpell(torch));
    let mut targeted = false;
    loop {
        match next(state) {
            Decision::ChooseEffectOption {
                player: P0,
                source,
                option_count: 2,
            } if source == torch => {
                act(
                    state,
                    Action::ChooseEffectOption(u16::from(bargain.is_some())),
                );
            }
            Decision::ChooseCostTargets { candidates, .. } => {
                let sacrifice = bargain.expect("a sacrifice was asked for but not bargained");
                assert!(
                    candidates.contains(&sacrifice),
                    "{sacrifice:?} not in {candidates:?}"
                );
                act(state, Action::ChooseCostTarget(sacrifice));
            }
            Decision::ChooseTargets { legal_targets, .. } => {
                assert!(
                    legal_targets.contains(&target),
                    "{target:?} not in {legal_targets:?}"
                );
                act(state, Action::ChooseTarget(target));
                targeted = true;
            }
            Decision::CastSpellOrPass { .. } => break,
            other => panic!("unexpected decision casting Torch the Tower: {other:?}"),
        }
    }
    assert!(targeted);
    // A lone eligible permanent is sacrificed without a separate choice.
    if let Some(sacrifice) = bargain {
        assert!(!state.players[P0.index()].battlefield.contains(&sacrifice));
    }
    let item = state.stack.last().expect("Torch the Tower on the stack");
    assert_eq!(item.source, torch);
    assert_eq!(
        item.v4.optional_additional_cost_paid,
        bargain.map(|_| OptionalAdditionalCostDef::Bargain)
    );
}

/// The permanents a bargain offers to sacrifice when P0 casts `torch`.
fn bargain_candidates(state: &GameState, torch: ObjectId) -> Vec<ObjectId> {
    let mut probe = state.clone();
    act(&mut probe, Action::CastSpell(torch));
    loop {
        match next(&mut probe) {
            Decision::ChooseEffectOption { source, .. } if source == torch => {
                act(&mut probe, Action::ChooseEffectOption(1))
            }
            Decision::ChooseCostTargets { candidates, .. } => return candidates,
            Decision::ChooseTargets { legal_targets, .. } => {
                act(&mut probe, Action::ChooseTarget(legal_targets[0]))
            }
            other => panic!("expected a bargain, got {other:?}"),
        }
    }
}

/// Resolves `player`'s bargained Torch the Tower up to its scry 1: the top
/// card goes to the bottom when `bottom`.
fn scry_one(state: &mut GameState, player: PlayerId, bottom: bool) {
    let top = state.players[player.index()].library[0];
    let decision = settle(state);
    let Some(Decision::ChooseEffectTargets {
        player: chooser,
        max_targets: 1,
        legal_targets,
        ..
    }) = decision
    else {
        panic!("scry 1, got {decision:?}");
    };
    assert_eq!(chooser, player);
    assert_eq!(legal_targets, vec![Target::Object(top)]);
    if bottom {
        // Choosing the one card fills the selection: it goes to the bottom.
        act(state, Action::ChooseEffectTarget(Target::Object(top)));
    } else {
        act(state, Action::FinishEffectSelection);
    }
}

#[test]
fn torch_the_tower_deals_two_damage_and_does_not_scry_unbargained() {
    let mut state = mountains();
    let skyfisher = put(&mut state, P1, "Kor Skyfisher", Zone::Battlefield);
    // An artifact is there to bargain, but P0 declines.
    let ring = put(&mut state, P0, "Sol Ring", Zone::Battlefield);
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    let library = state.players[0].library.clone();
    pool(&mut state, P0, &[R], 0);
    cast_torch(&mut state, torch, Target::Object(skyfisher), None);
    settled(&mut state);
    assert_eq!(zone(&state, skyfisher), Zone::Battlefield);
    assert_eq!(state.objects.get(skyfisher).damage, 2);
    assert_eq!(zone(&state, ring), Zone::Battlefield);
    assert_eq!(state.players[0].library, library, "no scry");
    assert_eq!(zone(&state, torch), Zone::Graveyard);
}

#[test]
fn torch_the_tower_exiles_a_creature_it_kills() {
    let mut state = mountains();
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    pool(&mut state, P0, &[R], 0);
    cast_torch(&mut state, torch, Target::Object(elves), None);
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Exile);
    assert!(state.exile.contains(&elves));
    assert!(!state.players[P1.index()].graveyard.contains(&elves));
}

#[test]
fn torch_the_tower_bargained_deals_three_damage_and_scries_one() {
    for bottom in [false, true] {
        let mut state = mountains();
        let skyfisher = put(&mut state, P1, "Kor Skyfisher", Zone::Battlefield);
        let treasure = put_token(&mut state, P0, "Treasure Token");
        let torch = put(&mut state, P0, TORCH, Zone::Hand);
        let top = state.players[0].library[0];
        let second = state.players[0].library[1];
        pool(&mut state, P0, &[R], 0);
        cast_torch(&mut state, torch, Target::Object(skyfisher), Some(treasure));
        assert!(!state.players[0].battlefield.contains(&treasure));
        scry_one(&mut state, P0, bottom);
        settled(&mut state);
        // Three damage kills the 2/3: it is exiled instead.
        assert_eq!(zone(&state, skyfisher), Zone::Exile);
        assert!(!state.players[P1.index()].graveyard.contains(&skyfisher));
        if bottom {
            assert_eq!(state.players[0].library[0], second);
            assert_eq!(state.players[0].library.last(), Some(&top));
        } else {
            assert_eq!(state.players[0].library[0], top);
        }
        assert_eq!(zone(&state, torch), Zone::Graveyard);
    }
}

#[test]
fn torch_the_tower_bargains_only_an_artifact_enchantment_or_token() {
    let mut state = mountains();
    let ring = put(&mut state, P0, "Sol Ring", Zone::Battlefield);
    let pestilence = put(&mut state, P0, "Pestilence", Zone::Battlefield);
    let token = put_token(&mut state, P0, "Human Soldier Token");
    let creature = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let land = put(&mut state, P0, "Mountain", Zone::Battlefield);
    let theirs = put(&mut state, P1, "Sol Ring", Zone::Battlefield);
    let angler = put(&mut state, P1, "Gurmag Angler", Zone::Battlefield);
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    pool(&mut state, P0, &[R], 0);
    priority(&mut state);
    let candidates = bargain_candidates(&state, torch);
    assert_eq!(candidates.len(), 3, "{candidates:?}");
    for eligible in [ring, pestilence, token] {
        assert!(candidates.contains(&eligible));
    }
    for other in [creature, land, theirs] {
        assert!(!candidates.contains(&other));
    }

    // Bargaining the enchantment pays the cost.
    cast_torch(&mut state, torch, Target::Object(angler), Some(pestilence));
    assert_eq!(zone(&state, pestilence), Zone::Graveyard);
    scry_one(&mut state, P0, false);
    settled(&mut state);
    assert_eq!(state.objects.get(angler).damage, 3);
}

#[test]
fn torch_the_tower_targets_only_a_creature_or_planeswalker() {
    let mut state = mountains();
    let creature = put(&mut state, P1, "Kor Skyfisher", Zone::Battlefield);
    let mine = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let liliana = put(&mut state, P1, "Liliana of the Veil", Zone::Hand);
    move_to(&mut state, liliana, Zone::Battlefield);
    let artifact = put(&mut state, P1, "Sol Ring", Zone::Battlefield);
    let land = put(&mut state, P1, "Mountain", Zone::Battlefield);
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    pool(&mut state, P0, &[R], 0);
    let targets = targets_offered(&state, torch);
    for legal in [creature, mine, liliana] {
        assert!(targets.contains(&Target::Object(legal)), "{legal:?}");
    }
    for illegal in [artifact, land] {
        assert!(!targets.contains(&Target::Object(illegal)), "{illegal:?}");
    }
    assert!(!targets.contains(&Target::Player(P1)));
    assert!(!targets.contains(&Target::Player(P0)));
}

#[test]
fn torch_the_tower_damages_a_planeswalker_and_exiles_it_if_it_dies() {
    // Two damage leaves Liliana (3 loyalty) at 1.
    let mut state = mountains();
    let liliana = put(&mut state, P1, "Liliana of the Veil", Zone::Hand);
    move_to(&mut state, liliana, Zone::Battlefield);
    assert_eq!(
        mtg_kernel::planeswalker_v1::loyalty(&state, liliana),
        Some(3)
    );
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    pool(&mut state, P0, &[R], 0);
    cast_torch(&mut state, torch, Target::Object(liliana), None);
    settled(&mut state);
    assert_eq!(zone(&state, liliana), Zone::Battlefield);
    assert_eq!(
        mtg_kernel::planeswalker_v1::loyalty(&state, liliana),
        Some(1)
    );

    // Bargained, three damage leaves her with no loyalty: she would be put
    // into the graveyard, and is exiled instead.
    let mut state = mountains();
    let liliana = put(&mut state, P1, "Liliana of the Veil", Zone::Hand);
    move_to(&mut state, liliana, Zone::Battlefield);
    let clue = put_token(&mut state, P0, "Clue Token");
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    pool(&mut state, P0, &[R], 0);
    cast_torch(&mut state, torch, Target::Object(liliana), Some(clue));
    scry_one(&mut state, P0, false);
    settled(&mut state);
    assert_eq!(zone(&state, liliana), Zone::Exile);
    assert!(!state.players[P1.index()].graveyard.contains(&liliana));
}

#[test]
fn torch_the_tower_exiles_a_damaged_permanent_that_dies_later_this_turn_only() {
    // It survives the damage, then dies later in the turn: exiled.
    let mut state = mountains();
    let skyfisher = put(&mut state, P1, "Kor Skyfisher", Zone::Battlefield);
    let bystander = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    pool(&mut state, P0, &[R], 0);
    cast_torch(&mut state, torch, Target::Object(skyfisher), None);
    settled(&mut state);
    assert_eq!(zone(&state, skyfisher), Zone::Battlefield);
    let mut later = state.clone();
    move_to(&mut later, skyfisher, Zone::Graveyard);
    assert_eq!(zone(&later, skyfisher), Zone::Exile);
    // A permanent it did not deal damage to dies normally.
    move_to(&mut later, bystander, Zone::Graveyard);
    assert_eq!(zone(&later, bystander), Zone::Graveyard);
    // Another spell's lethal damage the same turn: exiled too.
    let mut bolted = state.clone();
    let bolt = put(&mut bolted, P0, "Lightning Bolt", Zone::Hand);
    pool(&mut bolted, P0, &[R], 0);
    cast(&mut bolted, bolt, Target::Object(skyfisher));
    settled(&mut bolted);
    assert_eq!(zone(&bolted, skyfisher), Zone::Exile);

    // On a later turn, the effect has ended.
    to_opponents_main_phase(&mut state);
    assert_eq!(zone(&state, skyfisher), Zone::Battlefield);
    assert_eq!(state.objects.get(skyfisher).damage, 0);
    move_to(&mut state, skyfisher, Zone::Graveyard);
    assert_eq!(zone(&state, skyfisher), Zone::Graveyard);
}

#[test]
fn torch_the_tower_forgets_a_permanent_that_changed_zones() {
    // The damaged Gurmag Angler is flickered by Daydream: the new object was
    // never dealt damage by Torch the Tower and dies normally.
    let mut state = plains();
    let angler = put(&mut state, P0, "Gurmag Angler", Zone::Battlefield);
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    pool(&mut state, P0, &[R], 0);
    cast_torch(&mut state, torch, Target::Object(angler), None);
    settled(&mut state);
    assert_eq!(state.objects.get(angler).damage, 2);
    let mut unflickered = state.clone();
    move_to(&mut unflickered, angler, Zone::Graveyard);
    assert_eq!(zone(&unflickered, angler), Zone::Exile);

    let daydream = put(&mut state, P0, DAYDREAM, Zone::Hand);
    pool(&mut state, P0, &[W], 0);
    cast(&mut state, daydream, Target::Object(angler));
    settled(&mut state);
    assert_eq!(zone(&state, angler), Zone::Battlefield);
    assert_eq!(state.objects.get(angler).damage, 0);
    assert_eq!(power_toughness(&state, angler), (6, 6));
    move_to(&mut state, angler, Zone::Graveyard);
    assert_eq!(zone(&state, angler), Zone::Graveyard);
}

#[test]
fn torch_the_tower_does_nothing_when_its_target_is_gone() {
    let mut state = mountains();
    let angler = put(&mut state, P1, "Gurmag Angler", Zone::Battlefield);
    let treasure = put_token(&mut state, P0, "Treasure Token");
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    let library = state.players[0].library.clone();
    pool(&mut state, P0, &[R], 0);
    cast_torch(&mut state, torch, Target::Object(angler), Some(treasure));
    // In response, the creature leaves and comes back: a new object.
    move_to(&mut state, angler, Zone::Hand);
    move_to(&mut state, angler, Zone::Battlefield);
    settled(&mut state);
    // The only target is illegal: no damage and no scry, even bargained.
    assert_eq!(zone(&state, angler), Zone::Battlefield);
    assert_eq!(state.objects.get(angler).damage, 0);
    assert_eq!(state.players[0].library, library);
    assert_eq!(zone(&state, torch), Zone::Graveyard);
    move_to(&mut state, angler, Zone::Graveyard);
    assert_eq!(zone(&state, angler), Zone::Graveyard);
}

#[test]
fn torch_the_tower_prevented_damage_does_not_exile() {
    let mut state = mountains();
    let elves = put(&mut state, P1, "Llanowar Elves", Zone::Battlefield);
    // P0 first casts Prismatic Strands naming red: Torch's damage is
    // prevented, so the creature was never dealt damage by it.
    let strands = put(&mut state, P0, "Prismatic Strands", Zone::Hand);
    pool(&mut state, P0, &[W], 2);
    assert!(castable(&mut state, strands));
    act(&mut state, Action::CastSpell(strands));
    let decision = settle(&mut state);
    let Some(Decision::ChooseEffectOption {
        option_count: 5, ..
    }) = decision
    else {
        panic!("Prismatic Strands color, got {decision:?}");
    };
    // W, U, B, R, G.
    act(&mut state, Action::ChooseEffectOption(3));
    settled(&mut state);
    let torch = put(&mut state, P0, TORCH, Zone::Hand);
    pool(&mut state, P0, &[R], 0);
    cast_torch(&mut state, torch, Target::Object(elves), None);
    settled(&mut state);
    assert_eq!(zone(&state, elves), Zone::Battlefield);
    assert_eq!(state.objects.get(elves).damage, 0);
    move_to(&mut state, elves, Zone::Graveyard);
    assert_eq!(zone(&state, elves), Zone::Graveyard);
}

#[test]
fn torch_the_tower_cast_by_the_opponent_bargains_and_scries_their_library() {
    let mut state = mountains();
    let elves = put(&mut state, P0, "Llanowar Elves", Zone::Battlefield);
    let token = put_token(&mut state, P1, "Treasure Token");
    let torch = put(&mut state, P1, TORCH, Zone::Hand);
    state.active_player = P1;
    state.priority_player = P1;
    let p0_library = state.players[0].library.clone();
    let top = state.players[1].library[0];
    pool(&mut state, P1, &[R], 0);
    act(&mut state, Action::CastSpell(torch));
    loop {
        match next(&mut state) {
            Decision::ChooseEffectOption {
                player: P1, source, ..
            } if source == torch => act(&mut state, Action::ChooseEffectOption(1)),
            Decision::ChooseCostTargets { candidates, .. } => {
                assert_eq!(candidates, vec![token]);
                act(&mut state, Action::ChooseCostTarget(token));
            }
            Decision::ChooseTargets { .. } => {
                act(&mut state, Action::ChooseTarget(Target::Object(elves)))
            }
            Decision::CastSpellOrPass { .. } => break,
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(
        state
            .stack
            .last()
            .map(|item| item.v4.optional_additional_cost_paid),
        Some(Some(OptionalAdditionalCostDef::Bargain))
    );
    assert!(!state.players[P1.index()].battlefield.contains(&token));
    scry_one(&mut state, P1, true);
    settled(&mut state);
    assert_eq!(state.players[1].library.last(), Some(&top));
    assert_eq!(state.players[0].library, p0_library);
    assert_eq!(zone(&state, elves), Zone::Exile);
    assert!(state.players[P1.index()].graveyard.contains(&torch));
}
