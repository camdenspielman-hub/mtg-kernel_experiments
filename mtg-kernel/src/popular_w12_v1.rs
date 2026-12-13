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

use crate::card_def::{CardType, Keywords, Subtype, TargetSpec};
use crate::effect::{
    EffectContinuation, EffectFrame, EffectObjectBinding, EffectOp, ExecCtx, ObjectRef, PlayerRef,
};
use crate::eternal_cards_v1::e3::{self, E3ChoiceKindV1, E3ChoiceV1};
use crate::eternal_cards_v1::EternalOpV1;
use crate::event;
use crate::ids::{ObjectId, PlayerId};
use crate::standard_cards_v1::{StandardOpV1, StandardTargetV1};
use crate::state::{GameState, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

const WARG: &str = "Bejeweled Warg";
const HYDRA: &str = "Guiding Hydra";
const TREASURE_TOKEN: &str = "Treasure Token";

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
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match self {
            Self::PracticedOffense | Self::GuidingHydraCombat => true,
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
    }
}

pub(crate) fn execute(leaf: &OpV1, ctx: &ExecCtx, state: &mut GameState) {
    match leaf {
        // Both choices run in `drive`.
        OpV1::PracticedOffense | OpV1::GuidingHydraCombat => {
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

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        WARG => &WARG_TRIGGERS,
        HYDRA => &HYDRA_TRIGGERS,
        _ => &[],
    }
}

/// Placement-time modes of this lane's modal triggers.
pub(crate) fn trigger_modes(name: &str, effect: &EffectOp) -> Option<Vec<(TargetSpec, EffectOp)>> {
    (name == WARG && *effect == warg_combat_damage()).then(warg_modes)
}

/// Chosen mode branches, which resolve as programs owned by their card.
pub(crate) fn delayed_effect_matches(name: &str, effect: &EffectOp) -> bool {
    name == WARG && warg_modes().iter().any(|(_, branch)| branch == effect)
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    match name {
        WARG if *effect == warg_combat_damage() => Some(TargetSpec::None),
        WARG => warg_modes()
            .into_iter()
            .find(|(_, branch)| branch == effect)
            .map(|(spec, _)| spec),
        HYDRA if *effect == hydra_combat() => Some(TargetSpec::None),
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
