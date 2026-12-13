//! Card programs, triggers and choices for the December 2026 Standard
//! top-10 lane w16: Dimir Reanimator.
//! Cards: Deceit, Theorix Charm, Uldaros Theorix, Winternight Stories, Doomsday Excruciator.
//!
//! The build-time hooks are in `build_popular_w16_v1.rs`. Leaf ops and
//! choices are appended to the enums below, never reordered.
//!
//! Theorix Charm is a three-mode spell: its counter is the printed program
//! (Spell Pierce's `CounterTargetUnlessPaysGeneric`), the -2/-2 and the
//! mill-then-draw are `mode2_for` and `mode3_for`.
//!
//! Winternight Stories draws three, then discards two cards unless its
//! controller discards a creature card (`OpV1::DiscardUnlessV1`, a private
//! choice of up to one matching hand card; declining, or holding none, is an
//! ordinary terminal discard of two).
//!
//! Harmonize (702.180) is carried as the card's flashback cost, which gives
//! the graveyard cast for that cost and the exile whenever the spell leaves
//! the stack. `has_harmonize` marks the cost as harmonize: the convoke stage
//! of the cast (`standard_cast_convoke`) then offers up to one untapped
//! creature its caster controls to tap, and `spell_costs_v1` reduces the
//! total cost by generic mana equal to that creature's power. That creature
//! is not a mana source for the rest of the payment.
//!
//! Deceit reuses Vibrance's and Wistfulness's machinery (Vintage Cube wave
//! C7c). Its evoke cost {U/B}{U/B} is an `AltCostDef`; casting for it is
//! recorded in wave E7b's `evoked_casts` table (`eternal_cube_c7c_v1::
//! note_evoked_casts`), and E7b's `EvokedEntersV1` trigger sacrifices it. The
//! mana of each color spent to cast it is recorded at payment finalization
//! (`eternal_cube_c7c_v1::note_mana_by_color`, `SpellManaByColorV1`), so the
//! intervening-if "if {U}{U} was spent to cast it" is C7c's
//! `EntersIfColorSpentAtLeastV1 { U, 2 }`. That counts every blue mana spent
//! on the whole cost, generic included. A permanent that was not cast had no
//! mana spent on it, so neither color trigger fires when Deceit is put onto
//! the battlefield from a graveyard. What was spent cannot change after the
//! cast, so the resolution-time half of the intervening-if always holds,
//! even after an evoked Deceit has been sacrificed.

use crate::card_def::{CardDef, CardType, DynamicValueDef, TargetSpec, CARD_DEFS};
use crate::effect::{
    EffectCond, EffectContinuation, EffectFrame, EffectObjectBinding, EffectOp, ExecCtx, ObjectRef,
    PlayerRef, TargetRef,
};
use crate::eternal_cards_v1::e3::{self, E3ChoiceKindV1, E3ChoiceV1};
use crate::eternal_cards_v1::{EternalOpV1, EternalTriggerV1};
use crate::eternal_cube_c7c_v1::C7cTriggerV1;
use crate::eternal_vintage_e7b_v1::E7bTriggerV1;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaColor;
use crate::standard_cards_v1::{StandardOpV1, StandardTargetV1, StandardTriggerV1};
use crate::state::{GameState, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

pub const DECEIT: &str = "Deceit";
pub const THEORIX_CHARM: &str = "Theorix Charm";
pub const WINTERNIGHT_STORIES: &str = "Winternight Stories";

/// The cards whose flashback cost is a printed harmonize cost.
const HARMONIZE: &[&str] = &[WINTERNIGHT_STORIES];

/// Whether `def`'s flashback cost is its harmonize cost (702.180).
pub(crate) fn has_harmonize(def: &CardDef) -> bool {
    def.flashback.is_some() && HARMONIZE.contains(&def.name)
}

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW16V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// "Then discard `otherwise` cards unless you discard a `filter` card."
    /// The controller privately chooses up to one matching card from their
    /// hand; declining, or holding none, discards `otherwise` cards as an
    /// ordinary terminal discard. Like `DiscardCards`, it must be the
    /// program's terminal leaf.
    DiscardUnlessV1 {
        filter: HandCardFilterV1,
        otherwise: u8,
    },
}

/// The hand cards a `DiscardUnlessV1` accepts instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HandCardFilterV1 {
    /// A creature card (Winternight Stories).
    Creature,
}

impl HandCardFilterV1 {
    fn matches(self, def: &CardDef) -> bool {
        match self {
            // Grist is a creature card everywhere but the battlefield.
            Self::Creature => {
                def.has_type(CardType::Creature)
                    || crate::eternal_cube_c9c_v1::is_grist_card(def.name)
            }
        }
    }
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match self {
            Self::DiscardUnlessV1 { .. } => true,
        }
    }
}

fn op(leaf: OpV1) -> EffectOp {
    EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::PopularW16V1(leaf)))
}

pub(crate) fn drive(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    leaf: &OpV1,
    path: Vec<u16>,
) -> Result<bool, String> {
    match leaf {
        OpV1::DiscardUnlessV1 { filter, otherwise } => {
            offer_discard_unless(state, continuation, *filter, *otherwise, path)
        }
    }
}

pub(crate) fn execute(leaf: &OpV1, ctx: &ExecCtx, state: &mut GameState) {
    match leaf {
        // The choice runs in `drive`.
        OpV1::DiscardUnlessV1 { .. } => {
            state.engine.halted = Some((
                crate::engine::UnsupportedMechanic::InvalidEffectContinuation,
                ctx.source,
            ));
        }
    }
}

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        DECEIT => &DECEIT_TRIGGERS,
        _ => &[],
    }
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    match name {
        DECEIT if *effect == deceit_bounce() => Some(DECEIT_BOUNCE_TARGET),
        DECEIT if *effect == deceit_discard() => Some(TargetSpec::TargetOpponent),
        DECEIT if *effect == evoke_sacrifice() => Some(TargetSpec::None),
        _ => None,
    }
}

// ---- Deceit ----------------------------------------------------------------------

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

/// "When this creature enters, if {C}{C} was spent to cast it": at least two
/// mana of `color` was spent on its whole cost (wave C7c's record).
const fn two_spent(color: ManaColor) -> TriggerCondition {
    TriggerCondition::StandardV1(StandardTriggerV1::EternalV1(EternalTriggerV1::C7cV1(
        C7cTriggerV1::EntersIfColorSpentAtLeastV1 { color, amount: 2 },
    )))
}

/// Evoke (702.74a): "When this permanent enters, if its evoke cost was paid,
/// its controller sacrifices it" (wave E7b's condition).
const EVOKED: TriggerCondition = TriggerCondition::StandardV1(StandardTriggerV1::EternalV1(
    EternalTriggerV1::E7bV1(E7bTriggerV1::EvokedEntersV1),
));

const DECEIT_TRIGGERS: [TriggeredAbilityDef; 3] = [
    trigger(two_spent(ManaColor::U), deceit_bounce),
    trigger(two_spent(ManaColor::B), deceit_discard),
    trigger(EVOKED, evoke_sacrifice),
];

/// "Up to one other target nonland permanent": any controller's, never
/// Deceit itself.
const DECEIT_BOUNCE_TARGET: TargetSpec =
    TargetSpec::StandardV1(StandardTargetV1::UpToOneOtherNonlandPermanentV1);

/// Deceit's {U}{U} trigger: "return up to one other target nonland permanent
/// to its owner's hand." With no target chosen, or the target no longer
/// legal, it does nothing.
pub fn deceit_bounce() -> EffectOp {
    EffectOp::Conditional {
        cond: EffectCond::TargetIsLegalForAbility {
            index: 0,
            spec: DECEIT_BOUNCE_TARGET,
        },
        then: Box::new(EffectOp::MoveObject {
            object: ObjectRef::Target(0),
            to_zone: Zone::Hand,
        }),
        else_: Box::new(EffectOp::Sequence(Vec::new())),
    }
}

/// Deceit's {B}{B} trigger: "target opponent reveals their hand. You choose a
/// nonland card from it. That player discards that card." Grief's program.
pub fn deceit_discard() -> EffectOp {
    EffectOp::RevealTargetHandChooseNonlandDiscard {
        player: PlayerRef::Target(0),
    }
}

/// Evoke's sacrifice of the evoked permanent.
pub fn evoke_sacrifice() -> EffectOp {
    EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::SacrificeSourceV1))
}

// ---- Theorix Charm ---------------------------------------------------------------

/// Mode one: "Counter target noncreature spell unless its controller pays
/// {2}." Spell Pierce's program, with its `NoncreatureSpellOnStack` target.
pub fn theorix_counter() -> EffectOp {
    EffectOp::CounterTargetUnlessPaysGeneric {
        target: TargetRef::Target(0),
        generic: 2,
    }
}

/// Mode two: "Target creature gets -2/-2 until end of turn."
pub fn theorix_shrink() -> EffectOp {
    EffectOp::PumpTargetUntilEndOfTurnDynamic {
        target: TargetRef::Target(0),
        power: DynamicValueDef::Fixed(-2),
        toughness: DynamicValueDef::Fixed(-2),
    }
}

/// Mode three: "Mill three cards, then draw a card."
pub fn theorix_mill() -> EffectOp {
    EffectOp::Sequence(vec![
        EffectOp::MillCards {
            player: PlayerRef::Controller,
            count: 3,
        },
        EffectOp::DrawCards {
            player: PlayerRef::Controller,
            count: 1,
        },
    ])
}

// ---- Winternight Stories ---------------------------------------------------------

/// "Draw three cards. Then discard two cards unless you discard a creature
/// card." Harmonize {4}{U} is the card's flashback cost (`has_harmonize`).
pub fn winternight_stories() -> EffectOp {
    EffectOp::Sequence(vec![
        EffectOp::DrawCards {
            player: PlayerRef::Controller,
            count: 3,
        },
        op(OpV1::DiscardUnlessV1 {
            filter: HandCardFilterV1::Creature,
            otherwise: 2,
        }),
    ])
}

fn bind(state: &GameState, object: ObjectId) -> EffectObjectBinding {
    EffectObjectBinding {
        object,
        expected_zone: Zone::Hand,
        expected_zone_change_count: state.objects.get(object).zone_change_count,
    }
}

/// The cards in `player`'s hand that `filter` accepts, bound to their hand
/// incarnations, in hand order.
fn matching_hand_cards(
    state: &GameState,
    player: PlayerId,
    filter: HandCardFilterV1,
) -> Vec<EffectObjectBinding> {
    state.players[player.index()]
        .hand
        .iter()
        .copied()
        .filter(|&card| {
            let live = state.objects.get(card);
            live.zone == Zone::Hand
                && CARD_DEFS
                    .get(usize::from(live.card_def))
                    .is_some_and(|def| filter.matches(def))
        })
        .map(|card| bind(state, card))
        .collect()
}

/// The ordinary discard of `count` cards, staged as the next instruction at
/// this leaf's path.
fn push_discard(continuation: &mut EffectContinuation, count: u8, path: Vec<u16>) {
    continuation.frames.push(EffectFrame::Program {
        op: EffectOp::DiscardCards {
            player: PlayerRef::Controller,
            count: u32::from(count),
        },
        path,
    });
}

/// Offers the controller up to one matching card from their hand. With none
/// to offer, they discard `otherwise` cards at once.
fn offer_discard_unless(
    state: &GameState,
    continuation: &mut EffectContinuation,
    filter: HandCardFilterV1,
    otherwise: u8,
    path: Vec<u16>,
) -> Result<bool, String> {
    if !continuation.frames.is_empty() {
        return Err("a discard-unless must be the terminal effect leaf".into());
    }
    let player = continuation.ctx.controller;
    let bindings = matching_hand_cards(state, player, filter);
    if bindings.is_empty() {
        push_discard(continuation, otherwise, path);
        return Ok(false);
    }
    let choice = E3ChoiceV1 {
        kind: E3ChoiceKindV1::PopularW16V1(ChoiceV1::DiscardUnlessV1 { filter, otherwise }),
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
    Ok(true)
}

// ---- Choices ---------------------------------------------------------------------

/// E3 resolution choices owned by this lane.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChoiceV1 {
    /// `OpV1::DiscardUnlessV1`: up to one `filter` card from the
    /// controller's hand to discard instead of `otherwise` cards.
    DiscardUnlessV1 {
        filter: HandCardFilterV1,
        otherwise: u8,
    },
}

impl ChoiceV1 {
    pub(crate) fn chooser_private(&self) -> bool {
        match self {
            // The hand is hidden.
            Self::DiscardUnlessV1 { .. } => true,
        }
    }

    pub(crate) fn public_purpose(&self) -> crate::rl::TargetSelectionPurposeV4 {
        match self {
            Self::DiscardUnlessV1 { .. } => crate::rl::TargetSelectionPurposeV4::CardSelection,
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
        ChoiceV1::DiscardUnlessV1 { filter, otherwise } => {
            let player = continuation.ctx.controller;
            if choice.player != player || bindings.len() > 1 || !continuation.frames.is_empty() {
                return Err("the discard-unless choice changed".into());
            }
            let Some(selected) = bindings.first().copied() else {
                // Declined: discard `otherwise` cards.
                push_discard(continuation, *otherwise, choice.path.clone());
                return Ok(false);
            };
            if !choice.bindings.contains(&selected)
                || !matching_hand_cards(state, player, *filter).contains(&selected)
            {
                return Err("the discard-unless card left its owner's hand".into());
            }
            crate::engine::commit_discarded_card(state, selected.object);
            Ok(false)
        }
    }
}
