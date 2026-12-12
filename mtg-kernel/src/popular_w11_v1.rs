//! Card programs, triggers and choices for the December 2026 Standard
//! top-10 lane w11: Mono-Green Landfall (and the shared Meltstrider's Resolve).
//! Cards: Ba Sing Se, Demolition Field, Earthbender Ascension, Elven Passage, Esper Origins, Lumbering Worldwagon, Mightform Harmonizer, Mossborn Hydra, Sapling Nursery, Sazh's Chocobo, Meltstrider's Resolve, Pawpatch Formation, Warg Tactics, Treefolk Token.
//!
//! The build-time hooks are in `build_popular_w11_v1.rs`. Leaf ops and
//! choices are appended to the enums below, never reordered.

use crate::card_def::TargetSpec;
use crate::effect::{EffectContinuation, EffectObjectBinding, EffectOp, ExecCtx};
use crate::eternal_cards_v1::e3::E3ChoiceV1;
use crate::state::GameState;
use crate::trigger::TriggeredAbilityDef;
use serde::{Deserialize, Serialize};

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW11V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match *self {}
    }
}

pub(crate) fn drive(
    _state: &mut GameState,
    _continuation: &mut EffectContinuation,
    leaf: &OpV1,
    _path: Vec<u16>,
) -> Result<bool, String> {
    match *leaf {}
}

pub(crate) fn execute(leaf: &OpV1, _ctx: &ExecCtx, _state: &mut GameState) {
    match *leaf {}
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
