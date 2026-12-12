//! Card programs, triggers and choices for the December 2026 Standard
//! top-10 lane w11: Mono-Green Landfall (and the shared Meltstrider's Resolve).
//! Cards: Ba Sing Se, Demolition Field, Earthbender Ascension, Elven Passage, Esper Origins, Lumbering Worldwagon, Mightform Harmonizer, Mossborn Hydra, Sapling Nursery, Sazh's Chocobo, Meltstrider's Resolve, Pawpatch Formation, Warg Tactics, Treefolk Token.
//!
//! The build-time hooks are in `build_popular_w11_v1.rs`. Leaf ops and
//! choices are appended to the enums below, never reordered.
//!
//! - Mossborn Hydra: its FDN trample, entry counter and landfall doubling
//!   (`trigger::MOSSBORN_HYDRA_TRIGGERS`) are keyed by name and ungated, so
//!   the December registration only turns the card on.
//! - Sazh's Chocobo: "Landfall -- Whenever a land you control enters, put a
//!   +1/+1 counter on this creature." The counter goes on the exact
//!   battlefield incarnation that triggered
//!   (`BindPlusOnePlusOneCounterToTriggerSource`).
//! - Mightform Harmonizer: its landfall trigger targets a creature its
//!   controller controls and doubles that creature's power until end of turn
//!   (`DoubleTargetPowerUntilEndOfTurn`: +X/+0 where X is its power as the
//!   trigger resolves, 701.10e). Warp {2}{G} is the alternative cost from
//!   hand; the warped creature is exiled at the beginning of the next end
//!   step and may then be cast from exile on a later turn (Haliya's shape).
//! - Demolition Field: "{2}, {T}, Sacrifice this land" destroys target
//!   nonbasic land an opponent controls. That land's controller may search
//!   for a basic land card and put it onto the battlefield, then the
//!   ability's controller may do the same (Ghost Quarter's search, untapped,
//!   shuffling only after a search). Both searches happen even when the land
//!   survives (indestructible); neither happens when the target is illegal
//!   as the ability resolves, since it then doesn't resolve (608.2b).

use crate::card_def::TargetSpec;
use crate::effect::{
    EffectContinuation, EffectFrame, EffectObjectBinding, EffectOp, ExecCtx, ObjectRef, PlayerRef,
};
use crate::eternal_cards_v1::e3::E3ChoiceV1;
use crate::eternal_cards_v1::EternalOpV1;
use crate::eternal_legacy_e7a_v1::E7aOpV1;
use crate::ids::{ObjectId, PlayerId};
use crate::standard_cards_v1::{StandardOpV1, StandardTargetV1};
use crate::state::{GameState, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

const SAZHS_CHOCOBO: &str = "Sazh's Chocobo";
const MIGHTFORM_HARMONIZER: &str = "Mightform Harmonizer";

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW11V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// Demolition Field's ability: if target 0 is still a legal target,
    /// destroy it, then its controller may search, then the ability's
    /// controller may search. The searches are choices.
    DemolitionFieldV1,
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match *self {
            OpV1::DemolitionFieldV1 => true,
        }
    }
}

fn op(leaf: OpV1) -> EffectOp {
    EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::PopularW11V1(leaf)))
}

pub(crate) fn drive(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    leaf: &OpV1,
    path: Vec<u16>,
) -> Result<bool, String> {
    match leaf {
        OpV1::DemolitionFieldV1 => {
            demolition_field_resolve(state, continuation, path);
            Ok(false)
        }
    }
}

pub(crate) fn execute(leaf: &OpV1, ctx: &ExecCtx, state: &mut GameState) {
    match leaf {
        // Its searches are choices: it runs only in `drive`.
        OpV1::DemolitionFieldV1 => {
            state.engine.halted = Some((
                crate::engine::UnsupportedMechanic::InvalidEffectContinuation,
                ctx.source,
            ));
        }
    }
}

// ---- Demolition Field -------------------------------------------------------------

/// "Destroy target nonbasic land an opponent controls."
const DEMOLITION_FIELD_TARGET: TargetSpec =
    TargetSpec::StandardV1(StandardTargetV1::OpponentNonbasicLandV1);

/// Demolition Field's activated ability (after "{2}, {T}, Sacrifice this
/// land:").
pub fn demolition_field() -> EffectOp {
    op(OpV1::DemolitionFieldV1)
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

/// "... may search their library for a basic land card, put it onto the
/// battlefield, then shuffle", for `player`: Ghost Quarter's search, which
/// shuffles only when the player chooses to search.
fn may_search_basic_land(ctx: &ExecCtx, player: PlayerId) -> EffectOp {
    let searcher = if player == ctx.controller {
        PlayerRef::Controller
    } else {
        PlayerRef::Opponent
    };
    crate::eternal_cards_v1::may_search(
        searcher,
        EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::E7aV1(
            E7aOpV1::GhostQuarterSearchV1 { player },
        ))),
    )
}

fn demolition_field_resolve(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    path: Vec<u16>,
) {
    let ctx = &continuation.ctx;
    let Some(land) = legal_object_target(ctx, state, 0, DEMOLITION_FIELD_TARGET) else {
        // The only target is illegal: the ability doesn't resolve and no
        // player searches.
        return;
    };
    // "That land's controller" is read before the destruction.
    let land_controller = state.objects.get(land).controller;
    let program = EffectOp::Sequence(vec![
        EffectOp::DestroyObject {
            object: ObjectRef::Target(0),
        },
        may_search_basic_land(ctx, land_controller),
        may_search_basic_land(ctx, ctx.controller),
    ]);
    continuation
        .frames
        .push(EffectFrame::Program { op: program, path });
}

// ---- Triggers ---------------------------------------------------------------------

const fn triggered(condition: TriggerCondition, effect: fn() -> EffectOp) -> TriggeredAbilityDef {
    TriggeredAbilityDef {
        condition,
        home_zone: Zone::Battlefield,
        intervening_if_kicked: false,
        intervening_if_controls_another_source_card: false,
        face_index: 0,
        effect,
    }
}

/// Sazh's Chocobo: "put a +1/+1 counter on this creature."
fn chocobo_counter() -> EffectOp {
    EffectOp::BindPlusOnePlusOneCounterToTriggerSource
}

/// Mightform Harmonizer: "double the power of target creature you control
/// until end of turn."
fn harmonizer_double_power() -> EffectOp {
    EffectOp::DoubleTargetPowerUntilEndOfTurn { target_index: 0 }
}

/// Warp: "Exile this creature at the beginning of the next end step."
fn warp_exile() -> EffectOp {
    EffectOp::BindWarpExileToTriggerSource
}

const SAZHS_CHOCOBO_TRIGGERS: [TriggeredAbilityDef; 1] = [triggered(
    TriggerCondition::ControlledLandEnters,
    chocobo_counter,
)];

const MIGHTFORM_HARMONIZER_TRIGGERS: [TriggeredAbilityDef; 2] = [
    triggered(
        TriggerCondition::ControlledLandEnters,
        harmonizer_double_power,
    ),
    triggered(TriggerCondition::BeginningEndStepAfterWarp, warp_exile),
];

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        SAZHS_CHOCOBO => &SAZHS_CHOCOBO_TRIGGERS,
        MIGHTFORM_HARMONIZER => &MIGHTFORM_HARMONIZER_TRIGGERS,
        _ => &[],
    }
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    match name {
        MIGHTFORM_HARMONIZER if *effect == harmonizer_double_power() => {
            Some(TargetSpec::ControlledCreature)
        }
        SAZHS_CHOCOBO | MIGHTFORM_HARMONIZER
            if triggers_for(name).iter().any(|trigger| {
                crate::trigger::source_bound_trigger_program_matches(&(trigger.effect)(), effect)
            }) =>
        {
            Some(TargetSpec::None)
        }
        _ => None,
    }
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
