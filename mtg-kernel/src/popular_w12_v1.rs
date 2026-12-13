//! Card programs, triggers and choices for the December 2026 Standard
//! top-10 lane w12: Selesnya Aggro counters, Gene Pollinator and The Ooze.
//! Cards: Bejeweled Warg, Gene Pollinator, Guiding Hydra, Michelangelo, Weirdness to 11, Practiced Offense, The Ooze, Arachne, Psionic Weaver, Leatherhead, Swamp Stalker, Guerrilla Gorilla, Mutagen Token.
//!
//! The build-time hooks are in `build_popular_w12_v1.rs`. Leaf ops and
//! choices are appended to the enums below, never reordered.
//!
//! Bejeweled Warg's combat-damage trigger is modal: its mode is chosen as
//! the trigger is put on the stack (`trigger_modes`, read by
//! `trigger::unselected_trigger_modes`), and the counter mode's target is
//! chosen then too.
//!
//! Guiding Hydra enters with X +1/+1 counters through Walking Ballista's
//! spell program. Its beginning-of-combat trigger offers the Hydra itself
//! as an optional selection (`ChoiceV1::GuidingHydraCounter`) only while
//! that incarnation is on the battlefield with a +1/+1 counter to remove.
//!
//! Practiced Offense takes "target player" then "target creature"
//! (`StandardTargetV1::PlayerThenCreatureV1`). Each part acts only if its
//! own target is still legal as the spell resolves (608.2b); the choice of
//! double strike or lifelink is offered only when the creature target is.
//!
//! Gene Pollinator's mana ability is the engine cost
//! `ManaAbilityCostDef::TapSelfAndOtherUntappedControlledPermanentV1`.
//!
//! Michelangelo, Weirdness to 11's replacement ("that many plus one") is
//! applied where +1/+1 counters are placed: `plus_one_counter_total` for
//! counters an effect puts on a permanent (`event::try_add_plus_one_counters`
//! and `EffectOp::AddCountersToTarget`), and `apply_entry_counters` for the
//! counters a creature enters with, using the Michelangelos that were
//! already on the battlefield before the entry
//! (`ReplacementInputV48::plus_one_entry_bonuses_v1`). Each Michelangelo is
//! a separate replacement effect and applies once to each placement. It
//! applies after any doubling of the same placement.
//!
//! The Ooze's leave trigger (`TriggerV1::ControlledCreatureWithPlusOneCounterLeaves`)
//! reads the departed creature's last-known +1/+1 counters, which
//! `event::record_counter_lki` keeps while an Ooze could see the departure
//! (`reads_departure_counters`). The trigger looks back to the departure
//! (603.10a), and its program is fixed as it triggers
//! (`materialize_event`): one Mutagen token per counter.

use crate::card_def::{CardType, DynamicValueDef, Keywords, Subtype, TargetSpec, CARD_DEFS};
use crate::effect::{
    EffectContinuation, EffectFrame, EffectObjectBinding, EffectOp, ExecCtx, ObjectRef, PlayerRef,
};
use crate::eternal_cards_v1::e3::{self, E3ChoiceKindV1, E3ChoiceV1};
use crate::eternal_cards_v1::{EternalOpV1, EternalTriggerV1};
use crate::event::{self, CommittedEvent};
use crate::ids::{ObjectId, PlayerId};
use crate::standard_cards_v1::{StandardOpV1, StandardTargetV1, StandardTriggerV1};
use crate::state::{AbilitySourceContractV4, GameState, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

const WARG: &str = "Bejeweled Warg";
const HYDRA: &str = "Guiding Hydra";
const MICHELANGELO: &str = "Michelangelo, Weirdness to 11";
const OOZE: &str = "The Ooze";
const TREASURE_TOKEN: &str = "Treasure Token";
const MUTAGEN_TOKEN: &str = "Mutagen Token";

/// Practiced Offense's targets: "target player", then "target creature".
const PRACTICED_OFFENSE_TARGETS: TargetSpec =
    TargetSpec::StandardV1(StandardTargetV1::PlayerThenCreatureV1);

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW12V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// Practiced Offense: "Put a +1/+1 counter on each creature target
    /// player controls. Target creature gains your choice of double strike
    /// or lifelink until end of turn."
    PracticedOffense,
    /// Guiding Hydra: "At the beginning of combat on your turn, you may
    /// remove a +1/+1 counter from this creature. If you do, put a +1/+1
    /// counter on each other creature you control."
    GuidingHydraCombat,
    /// The Ooze's leave trigger as printed: "create a Mutagen token for each
    /// +1/+1 counter on it". It never resolves as such: the trigger fixes
    /// the departed creature's count as it triggers (`materialize_event`).
    OozeMutagens,
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match self {
            Self::PracticedOffense | Self::GuidingHydraCombat => true,
            Self::OozeMutagens => false,
        }
    }
}

fn op(leaf: OpV1) -> EffectOp {
    EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::PopularW12V1(leaf)))
}

pub(crate) fn drive(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    leaf: &OpV1,
    path: Vec<u16>,
) -> Result<bool, String> {
    match leaf {
        OpV1::PracticedOffense => {
            let grant = {
                let ctx = &continuation.ctx;
                practiced_offense_counters(ctx, state);
                state.engine.halted.is_none()
                    && crate::step_bound_v1::crossed_v1(state).is_ok()
                    && target_still_legal(ctx, state, 1)
            };
            if grant {
                // "Target creature gains your choice of double strike or
                // lifelink until end of turn."
                continuation.frames.push(EffectFrame::Program {
                    op: practiced_offense_keyword_choice(),
                    path,
                });
            }
            Ok(false)
        }
        OpV1::GuidingHydraCombat => Ok(offer_hydra_counter(state, continuation, path)),
        OpV1::OozeMutagens => {
            execute(leaf, &continuation.ctx, state);
            Ok(false)
        }
    }
}

pub(crate) fn execute(leaf: &OpV1, ctx: &ExecCtx, state: &mut GameState) {
    match leaf {
        // Both choices run in `drive`; The Ooze's template is replaced as
        // its trigger is created.
        OpV1::PracticedOffense | OpV1::GuidingHydraCombat | OpV1::OozeMutagens => {
            state.engine.halted = Some((
                crate::engine::UnsupportedMechanic::InvalidEffectContinuation,
                ctx.source,
            ));
        }
    }
}

/// Puts one +1/+1 counter, placed by `ctx.controller`, on each creature
/// `player` controls as this runs, other than `except`.
fn counter_on_each_creature(
    state: &mut GameState,
    ctx: &ExecCtx,
    player: PlayerId,
    except: Option<ObjectId>,
) {
    let creatures: Vec<ObjectId> = crate::eternal_legacy_e9a_v1::battlefield(state)
        .filter(|&object| {
            Some(object) != except
                && state.objects.get(object).controller == player
                && crate::engine::object_has_type(state, object, CardType::Creature)
        })
        .collect();
    for object in creatures {
        if crate::step_bound_v1::crossed_v1(state).is_err() {
            return;
        }
        if state.objects.get(object).zone != Zone::Battlefield {
            continue;
        }
        if event::add_plus_one_counters(state, object, ctx.controller, 1).is_err() {
            state.engine.halted = Some((
                crate::engine::UnsupportedMechanic::InvalidEffectContinuation,
                ctx.source,
            ));
            return;
        }
    }
}

// ---- Practiced Offense -------------------------------------------------------

/// Practiced Offense's spell program (also cast by flashback).
pub fn practiced_offense() -> EffectOp {
    op(OpV1::PracticedOffense)
}

/// Whether target `index` of Practiced Offense is the same incarnation and
/// still a legal target as the spell resolves (608.2b).
fn target_still_legal(ctx: &ExecCtx, state: &GameState, index: usize) -> bool {
    ctx.target_incarnation_matches(index, state)
        && crate::engine::effect_target_is_legal(
            state,
            ctx.source,
            ctx.controller,
            PRACTICED_OFFENSE_TARGETS,
            &ctx.targets,
            index,
        )
}

/// "Put a +1/+1 counter on each creature target player controls", if that
/// player is still a legal target.
fn practiced_offense_counters(ctx: &ExecCtx, state: &mut GameState) {
    let Some(&Target::Player(player)) = ctx.targets.first() else {
        return;
    };
    if target_still_legal(ctx, state, 0) {
        counter_on_each_creature(state, ctx, player, None);
    }
}

/// The two keyword options, in printed order: double strike, then lifelink.
fn practiced_offense_keyword_choice() -> EffectOp {
    EffectOp::Choice {
        controller: PlayerRef::Controller,
        options: [Keywords::DOUBLE_STRIKE, Keywords::LIFELINK]
            .into_iter()
            .map(|keyword| EffectOp::GrantKeywordTargetUntilEndOfTurn {
                object: ObjectRef::Target(1),
                keyword,
            })
            .collect(),
    }
}

// ---- Guiding Hydra -----------------------------------------------------------

/// "This creature enters with X +1/+1 counters on it." (Walking Ballista's
/// program; X is 0 unless the Hydra was cast.)
pub fn guiding_hydra() -> EffectOp {
    EffectOp::PutSourceOntoBattlefieldWithXPlusOneCounters
}

fn hydra_combat() -> EffectOp {
    op(OpV1::GuidingHydraCombat)
}

/// Offers the trigger's own Hydra incarnation, if it is still on the
/// battlefield with a +1/+1 counter, as an optional selection: selecting
/// it removes a counter. `false` when there is nothing to remove.
fn offer_hydra_counter(
    state: &GameState,
    continuation: &mut EffectContinuation,
    path: Vec<u16>,
) -> bool {
    let Some(source) = continuation.ctx.ability_source_contract else {
        return false;
    };
    if !hydra_can_remove(state, source.source, source.zone_change_count) {
        return false;
    }
    let binding = EffectObjectBinding {
        object: source.source,
        expected_zone: Zone::Battlefield,
        expected_zone_change_count: source.zone_change_count,
    };
    let choice = E3ChoiceV1 {
        kind: E3ChoiceKindV1::PopularW12V1(ChoiceV1::GuidingHydraCounter),
        player: continuation.ctx.controller,
        candidates: vec![Target::Object(source.source)],
        bindings: vec![binding],
        min: 0,
        max: 1,
        ordered: false,
        path,
        remaining: continuation.frames.clone(),
    };
    e3::offer(continuation, choice);
    true
}

/// Whether this exact Hydra incarnation is on the battlefield with a +1/+1
/// counter that can be removed.
fn hydra_can_remove(state: &GameState, hydra: ObjectId, zone_change_count: u32) -> bool {
    state.objects.try_get(hydra).is_some_and(|live| {
        live.zone == Zone::Battlefield
            && live.zone_change_count == zone_change_count
            && live.counters.plus1_plus1 > 0
            && !crate::state::object_is_phased_out(state, hydra)
    })
}

// ---- Bejeweled Warg ----------------------------------------------------------

fn create_treasure() -> EffectOp {
    EffectOp::CreateToken {
        token_def: crate::card_def::card_id_by_name(TREASURE_TOKEN)
            .expect("Treasure Token in CARD_DEFS"),
        controller: PlayerRef::Controller,
    }
}

/// Bejeweled Warg's modes, in printed order.
fn warg_modes() -> Vec<(TargetSpec, EffectOp)> {
    vec![
        // "Put a +1/+1 counter on target Wolf you control."
        (
            TargetSpec::ControlledCreatureWithSubtype(Subtype::Wolf),
            EffectOp::PutPlusOnePlusOneCounter {
                object: ObjectRef::Target(0),
            },
        ),
        // "Create a Treasure token."
        (TargetSpec::None, create_treasure()),
    ]
}

/// The mode marker of Bejeweled Warg's trigger, "Whenever this creature
/// deals combat damage to a player, choose one"; choosing a mode as the
/// trigger is put on the stack replaces it with that mode's program.
fn warg_combat_damage() -> EffectOp {
    EffectOp::Choice {
        controller: PlayerRef::Controller,
        options: warg_modes().into_iter().map(|(_, effect)| effect).collect(),
    }
}

// ---- Mutagen tokens ----------------------------------------------------------

fn mutagen_token() -> u16 {
    crate::card_def::card_id_by_name(MUTAGEN_TOKEN).expect("Mutagen Token in CARD_DEFS")
}

/// "Create a Mutagen token." (Michelangelo's enter trigger; The Ooze's
/// activated ability.)
fn create_mutagen() -> EffectOp {
    EffectOp::CreateToken {
        token_def: mutagen_token(),
        controller: PlayerRef::Controller,
    }
}

/// `count` Mutagen tokens, created together.
fn create_mutagens(count: i32) -> EffectOp {
    EffectOp::CreateTokensDynamic {
        token_def: mutagen_token(),
        controller: PlayerRef::Controller,
        count: DynamicValueDef::Fixed(count),
        tapped: false,
    }
}

// ---- Michelangelo, Weirdness to 11 -------------------------------------------

/// Michelangelos `controller` controls whose replacement applies now:
/// face up on the battlefield, not phased out, with their printed
/// abilities.
fn michelangelos(state: &GameState, controller: PlayerId) -> impl Iterator<Item = ObjectId> + '_ {
    crate::eternal_legacy_e9a_v1::battlefield(state).filter(move |&object| {
        let live = state.objects.get(object);
        live.zone == Zone::Battlefield
            && live.controller == controller
            && live.v4.face_down_v1.is_none()
            && live.v4.face_index == 0
            && CARD_DEFS
                .get(usize::from(live.card_def))
                .is_some_and(|def| def.name == MICHELANGELO && def.is_executable())
            && !crate::state::object_is_phased_out(state, object)
            && crate::continuous_characteristics_v1::printed_abilities_active(state, object)
    })
}

/// "If one or more +1/+1 counters would be put on a creature you control,
/// that many plus one +1/+1 counters are put on it instead." The number of
/// +1/+1 counters an effect puts on `recipient` once each Michelangelo its
/// controller controls has applied (`count` is the number after any
/// doubling). Fewer than one counter is not replaced.
pub(crate) fn plus_one_counter_total(
    state: &GameState,
    recipient: ObjectId,
    count: i32,
) -> Result<i32, String> {
    if count < 1 {
        return Ok(count);
    }
    let Some(live) = state.objects.try_get(recipient) else {
        return Ok(count);
    };
    if live.zone != Zone::Battlefield
        || !crate::engine::object_has_type(state, recipient, CardType::Creature)
    {
        return Ok(count);
    }
    let bonus = michelangelos(state, live.controller).count();
    let bonus = i32::try_from(bonus).map_err(|_| "+1/+1 counter overflow")?;
    count
        .checked_add(bonus)
        .ok_or_else(|| "+1/+1 counter overflow".into())
}

/// The Michelangelos whose replacement applies to a permanent entering under
/// `controller`, sampled before the entry: one entering at the same time
/// does not apply.
pub(crate) fn plus_one_entry_bonuses(
    state: &GameState,
    controller: PlayerId,
) -> Vec<AbilitySourceContractV4> {
    michelangelos(state, controller)
        .map(|object| AbilitySourceContractV4::capture(state, object))
        .collect()
}

/// A creature entering under its controller with one or more +1/+1
/// counters enters with that many plus one, for each Michelangelo that
/// controller already controlled (614.1c, 614.12). Runs after every other
/// entry counter, before any entry observer.
pub(crate) fn apply_entry_counters(
    state: &mut GameState,
    entrant: ObjectId,
    input: Option<&crate::doubling_season_v48::ReplacementInputV48>,
) -> Result<(), String> {
    let Some(input) = input else {
        return Ok(());
    };
    if input.plus_one_entry_bonuses_v1.is_empty() {
        return Ok(());
    }
    let live = state.objects.get(entrant);
    if live.zone != Zone::Battlefield
        || live.controller != input.controller
        || live.counters.plus1_plus1 < 1
        || !crate::engine::object_has_type(state, entrant, CardType::Creature)
    {
        return Ok(());
    }
    let bonus = input
        .plus_one_entry_bonuses_v1
        .iter()
        .filter(|source| source.source != entrant)
        .count();
    let total = live
        .counters
        .plus1_plus1
        .checked_add(i32::try_from(bonus).map_err(|_| "entry counter overflow")?)
        .ok_or("entry counter overflow")?;
    state.objects.get_mut(entrant).counters.plus1_plus1 = total;
    Ok(())
}

// ---- The Ooze ----------------------------------------------------------------

/// The Ooze: "{T}: Exile target card from a graveyard. Create a Mutagen
/// token." An illegal target counters the whole ability (608.2b).
pub fn ooze_exile() -> EffectOp {
    EffectOp::Sequence(vec![
        EffectOp::MoveAllTargets {
            to_zone: Zone::Exile,
        },
        create_mutagen(),
    ])
}

/// The Ooze's leave trigger as printed (see `OpV1::OozeMutagens`).
fn ooze_mutagens() -> EffectOp {
    op(OpV1::OozeMutagens)
}

/// Whether `effect` is The Ooze's leave trigger with its count fixed.
fn is_ooze_mutagens(effect: &EffectOp) -> bool {
    matches!(
        effect,
        EffectOp::CreateTokensDynamic {
            token_def,
            controller: PlayerRef::Controller,
            count: DynamicValueDef::Fixed(count),
            tapped: false,
        } if *token_def == mutagen_token() && *count >= 0
    )
}

/// Ooze permanents `controller` controls on the battlefield.
fn oozes(state: &GameState, controller: PlayerId) -> impl Iterator<Item = ObjectId> + '_ {
    crate::eternal_legacy_e9a_v1::battlefield(state).filter(move |&object| {
        let live = state.objects.get(object);
        live.zone == Zone::Battlefield
            && live.controller == controller
            && CARD_DEFS
                .get(usize::from(live.card_def))
                .is_some_and(|def| def.name == OOZE && def.is_executable())
    })
}

/// Whether the departing `object` (still on the battlefield) is a creature
/// with a +1/+1 counter whose controller controls The Ooze, so its counters
/// are kept as last-known information (`event::record_counter_lki`).
pub(crate) fn reads_departure_counters(state: &GameState, object: ObjectId) -> bool {
    let live = state.objects.get(object);
    live.zone == Zone::Battlefield
        && live.counters.plus1_plus1 > 0
        && crate::engine::object_has_type(state, object, CardType::Creature)
        && oozes(state, live.controller).next().is_some()
}

/// The +1/+1 counters `object`'s battlefield incarnation `generation` had as
/// it left, if it left as a creature.
fn departed_plus_one_counters(state: &GameState, object: ObjectId, generation: u32) -> Option<i32> {
    if !crate::eternal_legacy_e9a_v1::left_as_creature(state, object, generation) {
        return None;
    }
    Some(
        state
            .counter_lki_for(object, generation)
            .map_or(0, |counters| counters.plus1_plus1.max(0)),
    )
}

/// `object`'s zone-change generation before the move at the start of
/// `from_move` (each later move of it in the batch counts once).
fn generation_before_move(
    object: ObjectId,
    live_generation: u32,
    from_move: &[CommittedEvent],
) -> Option<u32> {
    let moves = from_move
        .iter()
        .filter(|event| match event {
            CommittedEvent::ZoneChange { object: moved, .. }
            | CommittedEvent::Draw {
                object: Some(moved),
                ..
            }
            | CommittedEvent::SpellCast { spell: moved, .. } => *moved == object,
            _ => false,
        })
        .count();
    live_generation.checked_sub(u32::try_from(moves).ok()?)
}

/// Trigger conditions owned by this lane, carried as
/// `EternalTriggerV1::PopularW12V1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerV1 {
    /// The Ooze: "Whenever a creature you control with a +1/+1 counter on
    /// it leaves the battlefield".
    ControlledCreatureWithPlusOneCounterLeaves,
}

const fn condition(kind: TriggerV1) -> TriggerCondition {
    TriggerCondition::StandardV1(StandardTriggerV1::EternalV1(
        EternalTriggerV1::PopularW12V1(kind),
    ))
}

/// Matches a battlefield departure of a creature that had a +1/+1 counter
/// on it as it left (last-known information), under the control of the
/// player who controlled `source` then. A leave trigger looks back in time
/// (603.10a): an Ooze that saw the departure triggers even if it left the
/// battlefield later in the same batch, and one that arrived later does
/// not.
pub(crate) fn trigger_matches(
    condition: TriggerV1,
    events: &[CommittedEvent],
    index: usize,
    source: ObjectId,
    state: &GameState,
) -> bool {
    match condition {
        TriggerV1::ControlledCreatureWithPlusOneCounterLeaves => {
            let Some(CommittedEvent::ZoneChange {
                object,
                from: Zone::Battlefield,
                to,
                controller_before,
            }) = events.get(index)
            else {
                return false;
            };
            if *to == Zone::Battlefield {
                return false;
            }
            let Some(live) = state.objects.try_get(*object) else {
                return false;
            };
            let counters =
                generation_before_move(*object, live.zone_change_count, &events[index..])
                    .and_then(|generation| departed_plus_one_counters(state, *object, generation));
            counters.is_some_and(|counters| counters > 0)
                && saw_departure(state, events, index, source, *controller_before)
        }
    }
}

/// Whether `source` was on the battlefield under `player`'s control, with
/// its printed abilities, when the departure at `events[index]` happened.
fn saw_departure(
    state: &GameState,
    events: &[CommittedEvent],
    index: usize,
    source: ObjectId,
    player: PlayerId,
) -> bool {
    let Some(live) = state.objects.try_get(source) else {
        return false;
    };
    let abilities_removed_before = |at: usize| {
        at.checked_sub(1)
            .and_then(|previous| events.get(previous))
            .is_some_and(|event| {
                matches!(event, CommittedEvent::PrintedAbilitiesRemovedBeforeZoneChange { object, .. } if *object == source)
            })
    };
    // An animated Ooze sees its own departure.
    if matches!(events.get(index), Some(CommittedEvent::ZoneChange { object, .. }) if *object == source)
    {
        return !abilities_removed_before(index);
    }
    let entered = |event: &CommittedEvent| matches!(event, CommittedEvent::ZoneChange { object, to: Zone::Battlefield, .. } if *object == source);
    let after = &events[index + 1..];
    let departure = after.iter().position(|event| {
        matches!(event, CommittedEvent::ZoneChange { object, from: Zone::Battlefield, .. } if *object == source)
    });
    match departure {
        // It left after the departure, under that player's control and with
        // its abilities, and had not just arrived.
        Some(at) => {
            let Some(CommittedEvent::ZoneChange {
                controller_before, ..
            }) = after.get(at)
            else {
                return false;
            };
            *controller_before == player
                && !abilities_removed_before(index + 1 + at)
                && !after[..at].iter().any(entered)
        }
        None => {
            live.zone == Zone::Battlefield
                && live.v4.face_index == 0
                && live.controller == player
                && CARD_DEFS
                    .get(usize::from(live.card_def))
                    .is_some_and(|def| def.is_executable())
                && crate::continuous_characteristics_v1::printed_abilities_active(state, source)
                && !after.iter().any(entered)
        }
    }
}

/// Fixes The Ooze's trigger to the departed creature's last-known +1/+1
/// counter count as it triggers: "create a Mutagen token for each +1/+1
/// counter on it".
pub(crate) fn materialize_event(
    effect: &EffectOp,
    event: &CommittedEvent,
    state: &GameState,
) -> Option<EffectOp> {
    if *effect != ooze_mutagens() {
        return None;
    }
    let CommittedEvent::ZoneChange {
        object,
        from: Zone::Battlefield,
        to,
        ..
    } = event
    else {
        return None;
    };
    if *to == Zone::Battlefield {
        return None;
    }
    let live = state.objects.try_get(*object)?;
    // Its latest departure from the battlefield as a creature.
    let counters = (0..live.zone_change_count)
        .rev()
        .find_map(|generation| departed_plus_one_counters(state, *object, generation))?;
    Some(create_mutagens(counters))
}

// ---- Triggered abilities -----------------------------------------------------

const fn trigger(condition: TriggerCondition, effect: fn() -> EffectOp) -> TriggeredAbilityDef {
    TriggeredAbilityDef {
        condition,
        home_zone: Zone::Battlefield,
        intervening_if_kicked: false,
        intervening_if_controls_another_source_card: false,
        face_index: 0,
        effect,
    }
}

const WARG_TRIGGERS: [TriggeredAbilityDef; 1] = [trigger(
    TriggerCondition::DealsCombatDamageToPlayer,
    warg_combat_damage,
)];

const HYDRA_TRIGGERS: [TriggeredAbilityDef; 1] = [trigger(
    TriggerCondition::BeginningOfControllerCombat,
    hydra_combat,
)];

const MICHELANGELO_TRIGGERS: [TriggeredAbilityDef; 1] =
    [trigger(TriggerCondition::Etb, create_mutagen)];

const OOZE_TRIGGERS: [TriggeredAbilityDef; 1] = [trigger(
    condition(TriggerV1::ControlledCreatureWithPlusOneCounterLeaves),
    ooze_mutagens,
)];

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        WARG => &WARG_TRIGGERS,
        HYDRA => &HYDRA_TRIGGERS,
        MICHELANGELO => &MICHELANGELO_TRIGGERS,
        OOZE => &OOZE_TRIGGERS,
        _ => &[],
    }
}

/// Placement-time modes of this lane's modal triggers.
pub(crate) fn trigger_modes(name: &str, effect: &EffectOp) -> Option<Vec<(TargetSpec, EffectOp)>> {
    (name == WARG && *effect == warg_combat_damage()).then(warg_modes)
}

/// Chosen mode branches and The Ooze's fixed token count, which resolve as
/// programs owned by their card.
pub(crate) fn delayed_effect_matches(name: &str, effect: &EffectOp) -> bool {
    match name {
        WARG => warg_modes().iter().any(|(_, branch)| branch == effect),
        OOZE => is_ooze_mutagens(effect),
        _ => false,
    }
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    match name {
        WARG if *effect == warg_combat_damage() => Some(TargetSpec::None),
        WARG => warg_modes()
            .into_iter()
            .find(|(_, branch)| branch == effect)
            .map(|(spec, _)| spec),
        HYDRA if *effect == hydra_combat() => Some(TargetSpec::None),
        MICHELANGELO if *effect == create_mutagen() => Some(TargetSpec::None),
        OOZE if *effect == ooze_mutagens() || is_ooze_mutagens(effect) => Some(TargetSpec::None),
        _ => None,
    }
}

// ---- Choices -----------------------------------------------------------------

/// E3 resolution choices owned by this lane.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChoiceV1 {
    /// Guiding Hydra: whether to remove a +1/+1 counter from the trigger's
    /// own Hydra (its only candidate; selecting none declines).
    GuidingHydraCounter,
}

impl ChoiceV1 {
    pub(crate) fn chooser_private(&self) -> bool {
        match self {
            // The battlefield is public.
            Self::GuidingHydraCounter => false,
        }
    }

    pub(crate) fn public_purpose(&self) -> crate::rl::TargetSelectionPurposeV4 {
        match self {
            Self::GuidingHydraCounter => crate::rl::TargetSelectionPurposeV4::PermanentSelection,
        }
    }
}

pub(crate) fn finish_selection(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    choice: &E3ChoiceV1,
    kind: &ChoiceV1,
    bindings: Vec<EffectObjectBinding>,
) -> Result<bool, String> {
    match kind {
        ChoiceV1::GuidingHydraCounter => {
            let player = continuation.ctx.controller;
            if choice.player != player || bindings.len() > 1 {
                return Err("Guiding Hydra's counter choice changed".into());
            }
            let Some(selected) = bindings.first().copied() else {
                // Declined: no counter is removed, so none is put.
                return Ok(false);
            };
            let Some(source) = continuation.ctx.ability_source_contract else {
                return Err("Guiding Hydra's trigger lost its source".into());
            };
            if !choice.bindings.contains(&selected)
                || selected.object != source.source
                || selected.expected_zone_change_count != source.zone_change_count
                || !hydra_can_remove(state, selected.object, selected.expected_zone_change_count)
            {
                return Err("Guiding Hydra can only remove a +1/+1 counter from itself".into());
            }
            // "Remove a +1/+1 counter from this creature" (as the Golgari
            // Grave-Troll cost does). "If you do, put a +1/+1 counter on
            // each other creature you control."
            state.objects.get_mut(selected.object).counters.plus1_plus1 -= 1;
            let ctx = continuation.ctx.clone();
            counter_on_each_creature(state, &ctx, player, Some(selected.object));
            Ok(false)
        }
    }
}
