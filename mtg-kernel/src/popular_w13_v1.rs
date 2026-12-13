//! Card programs, triggers and choices for the December 2026 Standard
//! top-10 lane w13: Azorius and Boros Momo, and Torch the Tower.
//! Cards: Daydream, Gleaming Bastion, Momo, Friendly Flier, Nurturing Pixie, Springleaf Drum, Starfield Shepherd, Steamcore Scholar, The Naked Time, Torch the Tower, Authority of the Consuls, Sunspine Lynx, Pyrrhic Strike.
//!
//! The build-time hooks are in `build_popular_w13_v1.rs`. Leaf ops and
//! choices are appended to the enums below, never reordered.
//!
//! - Gleaming Bastion: "{T}: Add {C}" is its primary mana ability; "{T}: Add
//!   {W} or {U}" is an additional one whose activation condition is Hidden
//!   Lair's (`ManaAbilityConditionDef::SourceEnteredThisTurnOrControlsBasicLandV1`):
//!   this land entered this turn, or its controller controls a basic land.
//! - Springleaf Drum: "{T}, Tap an untapped creature you control: Add one
//!   mana of any color" is Saruli Caretaker's rich mana ability
//!   (`ManaAbilityCostDef::TapSelfAndOtherUntappedControlledCreature`). The
//!   tapped creature is the action's cost target and may be summoning sick.
//! - Daydream: exiles target creature its controller controls, then returns
//!   that card to the battlefield under its owner's control with a +1/+1
//!   counter on it. The counter is installed as the card enters, after and in
//!   addition to the counters it enters with by its own abilities
//!   (`apply_entry_counters`), so counter replacements and entry observers
//!   see it. A token ceases to exist in exile, and a card a replacement
//!   effect put anywhere but exile is not returned. Flashback {2}{W} is
//!   `flashback_cost_for`.
//! - Torch the Tower: deals 2 damage to target creature or planeswalker, or 3
//!   if it was bargained (`OptionalAdditionalCostDef::Bargain`; a copy keeps
//!   the choice), and then a bargained spell scries 1. Every permanent its
//!   resolution actually dealt damage to (read from the committed damage
//!   events, so prevented damage counts for nothing) is exiled instead of
//!   dying for the rest of that turn (`replace_zone_change`, applied with the
//!   other "dies" replacements). The record names the exact battlefield
//!   incarnation, ends before the turn's cleanup step (514.2) and is cleared
//!   as the next turn begins.

use crate::card_def::{OptionalAdditionalCostDef, TargetSpec};
use crate::effect::{
    EffectCond, EffectContinuation, EffectObjectBinding, EffectOp, ExecCtx, PlayerRef, TargetRef,
};
use crate::eternal_cards_v1::e3::E3ChoiceV1;
use crate::eternal_cards_v1::EternalOpV1;
use crate::event::{self, CommittedEvent, ProposedEvent, ZoneChangeProposed};
use crate::ids::{ObjectId, PlayerId};
use crate::standard_cards_v1::StandardOpV1;
use crate::state::{GameState, ObjectLinkV4, Step, Target, Zone};
use crate::trigger::TriggeredAbilityDef;
use serde::{Deserialize, Serialize};

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW13V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// Daydream's exile and return.
    DaydreamV1,
    /// Torch the Tower's damage and its exile-instead record.
    TorchTheTowerDamageV1,
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match self {
            OpV1::DaydreamV1 | OpV1::TorchTheTowerDamageV1 => false,
        }
    }
}

fn op(leaf: OpV1) -> EffectOp {
    EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::PopularW13V1(leaf)))
}

pub(crate) fn drive(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    leaf: &OpV1,
    _path: Vec<u16>,
) -> Result<bool, String> {
    match leaf {
        OpV1::DaydreamV1 | OpV1::TorchTheTowerDamageV1 => {
            let ctx = continuation.ctx.clone();
            execute(leaf, &ctx, state);
            Ok(false)
        }
    }
}

pub(crate) fn execute(leaf: &OpV1, ctx: &ExecCtx, state: &mut GameState) {
    match leaf {
        OpV1::DaydreamV1 => daydream_resolve(ctx, state),
        OpV1::TorchTheTowerDamageV1 => torch_damage(ctx, state),
    }
}

pub(crate) fn triggers_for(_name: &str) -> &'static [TriggeredAbilityDef] {
    &[]
}

pub(crate) fn trigger_target_spec(_name: &str, _effect: &EffectOp) -> Option<TargetSpec> {
    None
}

/// E3 resolution choices owned by this lane.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChoiceV1 {}

impl ChoiceV1 {
    pub(crate) fn chooser_private(&self) -> bool {
        match *self {}
    }

    pub(crate) fn public_purpose(&self) -> crate::rl::TargetSelectionPurposeV4 {
        match *self {}
    }
}

pub(crate) fn finish_selection(
    _state: &mut GameState,
    _continuation: &mut EffectContinuation,
    _choice: &E3ChoiceV1,
    kind: &ChoiceV1,
    _bindings: Vec<EffectObjectBinding>,
) -> Result<bool, String> {
    match *kind {}
}

// ---- Per-game state ------------------------------------------------------------------

/// One permanent Torch the Tower dealt damage to, and the turn whose "this
/// turn" bounds the exile-instead effect.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TorchedV1 {
    /// The battlefield incarnation that was dealt the damage.
    pub permanent: ObjectLinkV4,
    pub turn: u32,
    pub active_player: PlayerId,
}

impl TorchedV1 {
    /// "This turn": the turn it was dealt damage in, up to that turn's
    /// cleanup step, where "this turn" effects end (514.2).
    fn current(&self, state: &GameState) -> bool {
        self.turn == state.turn_key_v1()
            && self.active_player == state.active_player
            && state.step != Step::Cleanup
    }
}

/// Per-game state of this lane.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateV1 {
    /// Torch the Tower: the permanents it dealt damage to this turn.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    torched: Vec<TorchedV1>,
    /// Daydream: the exile incarnation of the card it is returning. Scoped
    /// to that one zone change (popular lane w02's Persist shape).
    #[serde(skip)]
    returning: Option<ObjectLinkV4>,
}

impl StateV1 {
    pub(crate) fn is_empty(&self) -> bool {
        self.torched.is_empty() && self.returning.is_none()
    }
}

fn read_state(state: &GameState) -> Option<&StateV1> {
    state
        .eternal_v1
        .as_ref()
        .map(|eternal| &eternal.popular_w13)
}

fn state_mut(state: &mut GameState) -> &mut StateV1 {
    &mut state
        .eternal_v1
        .get_or_insert_with(Default::default)
        .popular_w13
}

/// Each turn begins with no Torch the Tower record: "this turn" has ended.
pub(crate) fn begin_turn(state: &mut GameState, _player: PlayerId) {
    if read_state(state).is_some_and(|lane| !lane.torched.is_empty()) {
        state_mut(state).torched.clear();
    }
}

// ---- Shared helpers ------------------------------------------------------------------

fn link(state: &GameState, object: ObjectId) -> ObjectLinkV4 {
    ObjectLinkV4 {
        object,
        zone_change_count: state.objects.get(object).zone_change_count,
    }
}

/// Target `index` of `ctx`, if it is the same incarnation and still a legal
/// target for `spec`.
fn legal_object_target(
    ctx: &ExecCtx,
    state: &GameState,
    index: usize,
    spec: TargetSpec,
) -> Option<ObjectId> {
    let Some(Target::Object(object)) = ctx.targets.get(index).copied() else {
        return None;
    };
    (ctx.target_incarnation_matches(index, state)
        && crate::engine::effect_target_is_legal(
            state,
            ctx.source,
            ctx.controller,
            spec,
            &ctx.targets,
            index,
        ))
    .then_some(object)
}

fn stopped(state: &GameState) -> bool {
    state.engine.halted.is_some() || crate::step_bound_v1::crossed_v1(state).is_err()
}

// ---- Daydream --------------------------------------------------------------------------

const DAYDREAM_TARGET: TargetSpec = TargetSpec::ControlledCreature;

/// Daydream: "Exile target creature you control, then return that card to
/// the battlefield under its owner's control with a +1/+1 counter on it."
pub fn daydream() -> EffectOp {
    op(OpV1::DaydreamV1)
}

fn daydream_resolve(ctx: &ExecCtx, state: &mut GameState) {
    let Some(creature) = legal_object_target(ctx, state, 0, DAYDREAM_TARGET) else {
        return;
    };
    if event::try_propose_and_commit(state, ProposedEvent::zone_change(creature, Zone::Exile))
        .is_err()
        || stopped(state)
    {
        return;
    }
    // "That card": a token ceased to exist, and a card a replacement effect
    // put elsewhere is not in exile to return.
    let Some(live) = state.objects.try_get(creature) else {
        return;
    };
    if live.zone != Zone::Exile
        || live.v4.is_token
        || live.spell_copy_origin.is_some()
        || !state.exile.contains(&creature)
    {
        return;
    }
    let owner = live.owner;
    // "With a +1/+1 counter on it": the card enters with it, on top of any
    // counters it enters with by its own abilities (`apply_entry_counters`).
    let exiled = link(state, creature);
    let previous = state_mut(state).returning.replace(exiled);
    let _ = event::try_propose_and_commit(
        state,
        ProposedEvent::zone_change_to_battlefield_under_controller(creature, owner),
    );
    state_mut(state).returning = previous;
}

/// Daydream's returning card enters with one more +1/+1 counter, scaled by
/// its controller's counter replacements. Called as each permanent enters,
/// after the counters it enters with by its own abilities; it applies only
/// to the next incarnation of the exiled card Daydream is returning.
pub(crate) fn apply_entry_counters(
    state: &mut GameState,
    object: ObjectId,
    input: Option<&crate::doubling_season_v48::ReplacementInputV48>,
) {
    let Some(returning) = read_state(state).and_then(|lane| lane.returning) else {
        return;
    };
    let live = state.objects.get(object);
    if returning.object != object
        || returning.zone_change_count.checked_add(1) != Some(live.zone_change_count)
        || live.zone != Zone::Battlefield
    {
        return;
    }
    let (controller, before) = (live.controller, live.counters.plus1_plus1);
    state_mut(state).returning = None;
    match crate::doubling_season_v48::entry_amount(state, input, controller, 1)
        .ok()
        .and_then(|amount| before.checked_add(amount))
    {
        Some(total) => state.objects.get_mut(object).counters.plus1_plus1 = total,
        None => {
            state.engine.halted = Some((
                crate::engine::UnsupportedMechanic::InvalidEffectContinuation,
                object,
            ))
        }
    }
}

// ---- Torch the Tower -------------------------------------------------------------------

const TORCH_TARGET: TargetSpec = TargetSpec::CreatureOrPlaneswalker;

/// Torch the Tower: "Torch the Tower deals 2 damage to target creature or
/// planeswalker. If this spell was bargained, instead it deals 3 damage to
/// that permanent and you scry 1. If a permanent dealt damage by Torch the
/// Tower would die this turn, exile it instead."
pub fn torch_the_tower() -> EffectOp {
    EffectOp::Sequence(vec![
        op(OpV1::TorchTheTowerDamageV1),
        EffectOp::Conditional {
            cond: EffectCond::OptionalAdditionalCostPaid(OptionalAdditionalCostDef::Bargain),
            then: Box::new(EffectOp::Scry {
                player: PlayerRef::Controller,
                count: 1,
            }),
            else_: Box::new(EffectOp::Sequence(Vec::new())),
        },
    ])
}

fn torch_damage(ctx: &ExecCtx, state: &mut GameState) {
    if legal_object_target(ctx, state, 0, TORCH_TARGET).is_none() {
        return;
    }
    let amount = if ctx.optional_additional_cost_paid == Some(OptionalAdditionalCostDef::Bargain) {
        3
    } else {
        2
    };
    let start = state.engine.event_history.len();
    crate::effect::execute(
        &EffectOp::DealDamage {
            target: TargetRef::Target(0),
            amount,
        },
        ctx,
        state,
    );
    if stopped(state) {
        return;
    }
    // "A permanent dealt damage by Torch the Tower": every permanent this
    // resolution's committed damage events name, with a positive amount.
    let damaged: Vec<ObjectId> = state
        .engine
        .event_history
        .get_range_v2(start..)
        .map(|events| {
            events
                .iter()
                .filter_map(|committed| match committed {
                    CommittedEvent::Damage {
                        source,
                        target: Target::Object(object),
                        amount,
                    } if *source == ctx.source && *amount > 0 => Some(*object),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default();
    let (turn, active_player) = state.turn_id_v1();
    for object in damaged {
        let on_battlefield = state
            .objects
            .try_get(object)
            .is_some_and(|live| live.zone == Zone::Battlefield);
        if !on_battlefield {
            continue;
        }
        let record = TorchedV1 {
            permanent: link(state, object),
            turn,
            active_player,
        };
        let lane = state_mut(state);
        lane.torched
            .retain(|entry| entry.turn == turn && entry.active_player == active_player);
        if !lane.torched.contains(&record) {
            lane.torched.push(record);
        }
    }
}

/// Torch the Tower's "If a permanent dealt damage by Torch the Tower would
/// die this turn, exile it instead." Applied with the other replacements of
/// a move from the battlefield to a graveyard.
pub(crate) fn replace_zone_change(state: &GameState, change: &mut ZoneChangeProposed) {
    if change.to_zone != Zone::Graveyard {
        return;
    }
    let Some(lane) = read_state(state) else {
        return;
    };
    if lane.torched.is_empty() {
        return;
    }
    let Some(live) = state.objects.try_get(change.object) else {
        return;
    };
    if live.zone != Zone::Battlefield {
        return;
    }
    let dealt_damage = lane.torched.iter().any(|entry| {
        entry.permanent.object == change.object
            && entry.permanent.zone_change_count == live.zone_change_count
            && entry.current(state)
    });
    if dealt_damage {
        change.to_zone = Zone::Exile;
    }
}
