//! Card programs, triggers and choices for the December 2026 Standard
//! top-10 lane w14: Jund Sacrifice.
//! Cards: Biotech Specialist, Greedy Freebooter, Lively Dirge, Obsessive Pursuit, Q, Stacking the Deck, Smaug the Magnificent, The Sackville-Bagginses, Umbral Collar Zealot, Witherbloom Charm, Chandra, Spark Hunter, Wolverine, Fierce Fighter, Test of Courage, Lander Token, Vehicle Token.
//!
//! The build-time hooks are in `build_popular_w14_v1.rs`. Leaf ops and
//! choices are appended to the enums below, never reordered.
//!
//! Umbral Collar Zealot and the Vehicle token have only activated abilities
//! (`build_popular_w14_v1::activated_ability_recipes_for`).

use crate::card_def::{DynamicValueDef, Subtype, TargetSpec};
use crate::effect::{
    EffectContinuation, EffectFrame, EffectObjectBinding, EffectOp, ExecCtx, ObjectRef, PlayerRef,
    TargetRef,
};
use crate::eternal_cards_v1::e3::{self, E3ChoiceKindV1, E3ChoiceV1};
use crate::eternal_cards_v1::EternalOpV1;
use crate::event::{self, ProposedEvent};
use crate::ids::PlayerId;
use crate::standard_cards_v1::StandardOpV1;
use crate::state::{GameState, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

const GREEDY_FREEBOOTER: &str = "Greedy Freebooter";
const SMAUG: &str = "Smaug the Magnificent";
const TREASURE_TOKEN: &str = "Treasure Token";

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW14V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// Witherbloom Charm's first mode: "You may sacrifice a permanent. If
    /// you do, draw two cards."
    WitherbloomSacrifice,
    /// Witherbloom Charm's third mode: "Destroy target nonland permanent
    /// with mana value 2 or less", for the announced incarnation only.
    DestroyTarget,
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match self {
            Self::WitherbloomSacrifice => true,
            Self::DestroyTarget => false,
        }
    }
}

fn op(leaf: OpV1) -> EffectOp {
    EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::PopularW14V1(leaf)))
}

pub(crate) fn drive(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    leaf: &OpV1,
    path: Vec<u16>,
) -> Result<bool, String> {
    match leaf {
        OpV1::WitherbloomSacrifice => Ok(offer_witherbloom_sacrifice(state, continuation, path)),
        other => {
            execute(other, &continuation.ctx, state);
            Ok(false)
        }
    }
}

pub(crate) fn execute(leaf: &OpV1, ctx: &ExecCtx, state: &mut GameState) {
    match leaf {
        OpV1::DestroyTarget => {
            // The spell is countered on resolution if its only target is
            // illegal; this keeps a stale incarnation out all the same.
            let Some(Target::Object(object)) = ctx.targets.first().copied() else {
                return;
            };
            if ctx.target_incarnation_matches(0, state)
                && state.objects.get(object).zone == Zone::Battlefield
            {
                crate::effect::execute(
                    &EffectOp::DestroyObject {
                        object: ObjectRef::Target(0),
                    },
                    ctx,
                    state,
                );
            }
        }
        // The choice runs in `drive`.
        OpV1::WitherbloomSacrifice => {
            state.engine.halted = Some((
                crate::engine::UnsupportedMechanic::InvalidEffectContinuation,
                ctx.source,
            ));
        }
    }
}

// ---- Witherbloom Charm -------------------------------------------------------

/// Mode one: "You may sacrifice a permanent. If you do, draw two cards."
pub fn witherbloom_sacrifice() -> EffectOp {
    op(OpV1::WitherbloomSacrifice)
}

/// Mode two: "You gain 5 life."
pub fn witherbloom_gain() -> EffectOp {
    EffectOp::GainLife {
        player: PlayerRef::Controller,
        amount: 5,
    }
}

/// Mode three: "Destroy target nonland permanent with mana value 2 or
/// less." The target filter is
/// `StandardTargetV1::NonlandPermanentManaValueAtMostV1(2)`, checked again
/// as the spell resolves.
pub fn witherbloom_destroy() -> EffectOp {
    op(OpV1::DestroyTarget)
}

/// Every permanent `player` controls, whoever owns it.
fn controlled_permanents(state: &GameState, player: PlayerId) -> Vec<EffectObjectBinding> {
    crate::eternal_legacy_e9a_v1::battlefield(state)
        .filter(|&object| state.objects.get(object).controller == player)
        .map(|object| EffectObjectBinding {
            object,
            expected_zone: Zone::Battlefield,
            expected_zone_change_count: state.objects.get(object).zone_change_count,
        })
        .collect()
}

/// Offers up to one permanent the controller controls. `false` when there is
/// none, so nothing is sacrificed and nothing is drawn.
fn offer_witherbloom_sacrifice(
    state: &GameState,
    continuation: &mut EffectContinuation,
    path: Vec<u16>,
) -> bool {
    let player = continuation.ctx.controller;
    let bindings = controlled_permanents(state, player);
    if bindings.is_empty() {
        return false;
    }
    let choice = E3ChoiceV1 {
        kind: E3ChoiceKindV1::PopularW14V1(ChoiceV1::WitherbloomSacrifice),
        player,
        candidates: bindings
            .iter()
            .map(|binding| Target::Object(binding.object))
            .collect(),
        bindings,
        min: 0,
        max: 1,
        ordered: false,
        path,
        remaining: continuation.frames.clone(),
    };
    e3::offer(continuation, choice);
    true
}

// ---- Triggered abilities ----------------------------------------------------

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

fn create_treasure() -> EffectOp {
    EffectOp::CreateToken {
        token_def: crate::card_def::card_id_by_name(TREASURE_TOKEN)
            .expect("Treasure Token in CARD_DEFS"),
        controller: PlayerRef::Controller,
    }
}

/// Greedy Freebooter: "When this creature dies, scry 1 and create a
/// Treasure token."
fn freebooter_dies() -> EffectOp {
    EffectOp::Sequence(vec![
        EffectOp::Scry {
            player: PlayerRef::Controller,
            count: 1,
        },
        create_treasure(),
    ])
}

const FREEBOOTER_TRIGGERS: [TriggeredAbilityDef; 1] = [TriggeredAbilityDef {
    home_zone: Zone::Graveyard,
    ..trigger(
        TriggerCondition::LeftBattlefieldToGraveyard,
        freebooter_dies,
    )
}];

/// Smaug: "Whenever Smaug attacks, he deals damage equal to the number of
/// Treasures you control to any target." The count is taken as the ability
/// resolves.
fn smaug_attacks() -> EffectOp {
    EffectOp::DealDamageDynamic {
        target: TargetRef::Target(0),
        amount: DynamicValueDef::ControlledPermanentsWithSubtype(Subtype::Treasure),
    }
}

/// Smaug: "At the beginning of your upkeep, create a Treasure token."
fn smaug_upkeep() -> EffectOp {
    create_treasure()
}

const SMAUG_TRIGGERS: [TriggeredAbilityDef; 2] = [
    trigger(TriggerCondition::Attacks, smaug_attacks),
    trigger(
        TriggerCondition::BeginningOfUpkeep {
            controller_only: true,
        },
        smaug_upkeep,
    ),
];

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        GREEDY_FREEBOOTER => &FREEBOOTER_TRIGGERS,
        SMAUG => &SMAUG_TRIGGERS,
        _ => &[],
    }
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    if name == SMAUG && *effect == smaug_attacks() {
        return Some(TargetSpec::AnyTarget);
    }
    triggers_for(name)
        .iter()
        .any(|def| (def.effect)() == *effect)
        .then_some(TargetSpec::None)
}

// ---- Choices ------------------------------------------------------------------

/// E3 resolution choices owned by this lane.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChoiceV1 {
    /// Witherbloom Charm: up to one permanent its controller controls, to
    /// sacrifice.
    WitherbloomSacrifice,
}

impl ChoiceV1 {
    pub(crate) fn chooser_private(&self) -> bool {
        match self {
            Self::WitherbloomSacrifice => false,
        }
    }

    pub(crate) fn public_purpose(&self) -> crate::rl::TargetSelectionPurposeV4 {
        match self {
            Self::WitherbloomSacrifice => crate::rl::TargetSelectionPurposeV4::PermanentSelection,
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
        ChoiceV1::WitherbloomSacrifice => {
            let player = continuation.ctx.controller;
            if choice.player != player || bindings.len() > 1 {
                return Err("Witherbloom Charm's sacrifice choice changed".into());
            }
            let Some(selected) = bindings.first().copied() else {
                // Declined: nothing sacrificed, so nothing is drawn.
                return Ok(false);
            };
            let live = state.objects.get(selected.object);
            if !choice.bindings.contains(&selected)
                || live.zone != Zone::Battlefield
                || live.zone_change_count != selected.expected_zone_change_count
                || live.controller != player
            {
                return Err("Witherbloom Charm can only sacrifice a permanent you control".into());
            }
            event::log_sacrifice(state, selected.object);
            event::propose_and_commit(
                state,
                ProposedEvent::zone_change(selected.object, Zone::Graveyard),
            );
            // A permanent a replacement keeps on the battlefield was not
            // sacrificed; one a replacement exiles instead still was.
            let sacrificed = state.objects.try_get(selected.object).is_none_or(|live| {
                live.zone != Zone::Battlefield
                    || live.zone_change_count != selected.expected_zone_change_count
            });
            if sacrificed {
                // "If you do, draw two cards": the next instruction at this
                // leaf's path, so draw replacements are offered as usual.
                continuation.frames.push(EffectFrame::Program {
                    op: EffectOp::DrawCards {
                        player: PlayerRef::Controller,
                        count: 2,
                    },
                    path: choice.path.clone(),
                });
            }
            Ok(false)
        }
    }
}
