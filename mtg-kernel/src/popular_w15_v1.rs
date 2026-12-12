//! Card programs, triggers and choices for the December 2026 Standard
//! top-10 lane w15: Dimir Control and 4c Control.
//! Cards: Break Under Pressure, Feed the Cycle, Georgiou, Terran Emperor, Ni'Var Science Academy, Nowhere to Run, Pit of Offerings, Terminal Criticism, M.O.D.O.K..
//!
//! The build-time hooks are in `build_popular_w15_v1.rs`. Leaf ops and
//! choices are appended to the enums below, never reordered.
//!
//! - Break Under Pressure: target opponent sacrifices a creature or
//!   planeswalker of the greatest mana value among theirs (Flare of Malice's
//!   filter), then its controller gains 2 life.
//! - Ni'Var Science Academy: a slowland whose "enters untapped" trigger is
//!   modal (flying until end of turn, or surveil 1). The mode is chosen as
//!   the trigger is put on the stack.
//! - Pit of Offerings: its entry trigger exiles up to three target cards
//!   from graveyards and links each exiled card to this exact Pit through
//!   `ObjectStateV4::exiled_by`. Its "{T}: Add one mana of any of the
//!   exiled cards' colors" is one gated additional mana ability per color
//!   (`ManaAbilityConditionDef::ExiledWithSourceHasColorV1`), the shape
//!   Plaza of Heroes and Reflecting Pool use. A zone change of either the
//!   Pit or the card clears the link (607.2a: a new object has no memory of
//!   the old one's exiled cards).

use crate::card_def::{Keywords, TargetSpec};
use crate::effect::{
    CreatureSacrificeFilter, EffectContinuation, EffectObjectBinding, EffectOp, ExecCtx, ObjectRef,
    PlayerRef,
};
use crate::eternal_cards_v1::e3::E3ChoiceV1;
use crate::eternal_cards_v1::{EternalOpV1, EternalTriggerV1};
use crate::event::{self, CommittedEvent, ProposedEvent};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaColor;
use crate::standard_cards_v1::{StandardOpV1, StandardTargetV1, StandardTriggerV1};
use crate::state::{GameState, ObjectLinkV4, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

const NIVAR: &str = "Ni'Var Science Academy";
const PIT: &str = "Pit of Offerings";

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW15V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// Pit of Offerings' entry trigger: exile every still-legal target card
    /// from its graveyard in one batch and link the exiled cards to the
    /// resolving Pit, if it is still the battlefield incarnation that
    /// triggered.
    ExileTargetCardsLinkedToSource,
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match *self {
            OpV1::ExileTargetCardsLinkedToSource => false,
        }
    }
}

fn op(leaf: OpV1) -> EffectOp {
    EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::PopularW15V1(leaf)))
}

pub(crate) fn drive(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    leaf: &OpV1,
    _path: Vec<u16>,
) -> Result<bool, String> {
    execute(leaf, &continuation.ctx, state);
    Ok(false)
}

pub(crate) fn execute(leaf: &OpV1, ctx: &ExecCtx, state: &mut GameState) {
    match leaf {
        OpV1::ExileTargetCardsLinkedToSource => exile_targets_linked(ctx, state),
    }
}

// ---- Break Under Pressure ---------------------------------------------------------

/// "Target opponent sacrifices a creature or planeswalker with the greatest
/// mana value among creatures and planeswalkers they control. You gain 2
/// life." The candidates are read as the sacrifice happens; a tie is the
/// sacrificing player's choice.
pub fn break_under_pressure() -> EffectOp {
    EffectOp::Sequence(vec![
        EffectOp::SacrificeCreature {
            player: PlayerRef::Target(0),
            filter: CreatureSacrificeFilter::GreatestManaValueCreatureOrPlaneswalkerV1,
        },
        EffectOp::GainLife {
            player: PlayerRef::Controller,
            amount: 2,
        },
    ])
}

// ---- Triggers ---------------------------------------------------------------------

/// Trigger conditions owned by this lane, carried as
/// `EternalTriggerV1::PopularW15V1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerV1 {
    /// "When this land enters untapped" (Ni'Var Science Academy).
    EntersUntapped,
}

const fn condition(kind: TriggerV1) -> TriggerCondition {
    TriggerCondition::StandardV1(StandardTriggerV1::EternalV1(
        EternalTriggerV1::PopularW15V1(kind),
    ))
}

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

/// Whether `condition` triggers on its source's own arrival.
pub(crate) fn arrival_condition(condition: TriggerV1) -> bool {
    match condition {
        TriggerV1::EntersUntapped => true,
    }
}

pub(crate) fn trigger_matches(
    condition: TriggerV1,
    events: &[CommittedEvent],
    index: usize,
    source: ObjectId,
    state: &GameState,
) -> bool {
    match condition {
        TriggerV1::EntersUntapped => {
            matches!(
                events[index],
                CommittedEvent::ZoneChange {
                    object,
                    to: Zone::Battlefield,
                    ..
                } if object == source
            ) && state
                .objects
                .try_get(source)
                .is_some_and(|live| live.zone == Zone::Battlefield && !live.tapped)
        }
    }
}

/// Ni'Var Science Academy's modes, in printed order.
fn nivar_modes() -> Vec<(TargetSpec, EffectOp)> {
    vec![
        // "Target creature gains flying until end of turn."
        (
            TargetSpec::Creature,
            EffectOp::GrantKeywordTargetUntilEndOfTurn {
                object: ObjectRef::Target(0),
                keyword: Keywords::FLYING,
            },
        ),
        // "Surveil 1."
        (
            TargetSpec::None,
            EffectOp::Surveil {
                player: PlayerRef::Controller,
                count: 1,
            },
        ),
    ]
}

/// The mode marker of Ni'Var Science Academy's trigger; choosing a mode as
/// the trigger is put on the stack replaces it with that mode's program.
fn nivar_entry() -> EffectOp {
    EffectOp::Choice {
        controller: PlayerRef::Controller,
        options: nivar_modes()
            .into_iter()
            .map(|(_, effect)| effect)
            .collect(),
    }
}

/// "When this land enters, exile up to three target cards from graveyards."
fn pit_entry() -> EffectOp {
    op(OpV1::ExileTargetCardsLinkedToSource)
}

const NIVAR_TRIGGERS: [TriggeredAbilityDef; 1] =
    [triggered(condition(TriggerV1::EntersUntapped), nivar_entry)];
const PIT_TRIGGERS: [TriggeredAbilityDef; 1] = [triggered(TriggerCondition::Etb, pit_entry)];

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        NIVAR => &NIVAR_TRIGGERS,
        PIT => &PIT_TRIGGERS,
        _ => &[],
    }
}

/// Placement-time modes of this lane's modal triggers.
pub(crate) fn trigger_modes(name: &str, effect: &EffectOp) -> Option<Vec<(TargetSpec, EffectOp)>> {
    (name == NIVAR && *effect == nivar_entry()).then(nivar_modes)
}

/// Chosen mode branches, which resolve as programs owned by their card.
pub(crate) fn delayed_effect_matches(name: &str, effect: &EffectOp) -> bool {
    name == NIVAR && nivar_modes().iter().any(|(_, branch)| branch == effect)
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    match name {
        NIVAR if *effect == nivar_entry() => Some(TargetSpec::None),
        NIVAR => nivar_modes()
            .into_iter()
            .find(|(_, branch)| branch == effect)
            .map(|(spec, _)| spec),
        PIT if *effect == pit_entry() => Some(TargetV1::UpToThreeCardsInGraveyards.spec()),
        _ => None,
    }
}

// ---- Pit of Offerings -------------------------------------------------------------

/// Target filters owned by this lane, carried as
/// `StandardTargetV1::PopularW15V1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetV1 {
    /// Pit of Offerings: "up to three target cards from graveyards", from
    /// either graveyard, all distinct.
    UpToThreeCardsInGraveyards,
}

impl TargetV1 {
    pub(crate) const fn spec(self) -> TargetSpec {
        TargetSpec::StandardV1(StandardTargetV1::PopularW15V1(self))
    }

    /// How many targets this filter takes, and how many at least.
    pub(crate) fn counts(self) -> (u8, u8) {
        match self {
            Self::UpToThreeCardsInGraveyards => (3, 0),
        }
    }

    pub(crate) fn zone(self) -> Zone {
        match self {
            Self::UpToThreeCardsInGraveyards => Zone::Graveyard,
        }
    }

    pub(crate) fn matches(
        self,
        _controller: PlayerId,
        object: ObjectId,
        state: &GameState,
    ) -> bool {
        let Some(live) = state.objects.try_get(object) else {
            return false;
        };
        match self {
            Self::UpToThreeCardsInGraveyards => {
                live.zone == Zone::Graveyard
                    && !live.v4.is_token
                    && live.spell_copy_origin.is_none()
                    && state.players[live.owner.index()]
                        .graveyard
                        .contains(&object)
            }
        }
    }

    pub(crate) fn legal(
        self,
        controller: PlayerId,
        prefix: &[Target],
        state: &GameState,
    ) -> Vec<Target> {
        if prefix.len() >= usize::from(self.counts().0) {
            return Vec::new();
        }
        [PlayerId::P0, PlayerId::P1]
            .into_iter()
            .flat_map(|player| state.players[player.index()].graveyard.iter().copied())
            .filter(|&card| !prefix.contains(&Target::Object(card)))
            .filter(|&card| self.matches(controller, card, state))
            .map(Target::Object)
            .collect()
    }
}

/// The battlefield incarnation that put the resolving ability on the stack,
/// if it is still there.
fn live_ability_source(ctx: &ExecCtx, state: &GameState) -> Option<ObjectLinkV4> {
    let live = state.objects.try_get(ctx.source)?;
    if live.zone != Zone::Battlefield
        || !state.players[live.controller.index()]
            .battlefield
            .contains(&ctx.source)
    {
        return None;
    }
    if let Some(contract) = ctx.ability_source_contract {
        if contract.source != ctx.source || contract.zone_change_count != live.zone_change_count {
            return None;
        }
    }
    Some(ObjectLinkV4 {
        object: ctx.source,
        zone_change_count: live.zone_change_count,
    })
}

fn exile_targets_linked(ctx: &ExecCtx, state: &mut GameState) {
    let mut moving: Vec<(ObjectId, u32)> = Vec::new();
    for (index, target) in ctx.targets.iter().enumerate() {
        let Target::Object(card) = *target else {
            continue;
        };
        if !ctx.target_incarnation_matches(index, state) {
            continue;
        }
        let live = state.objects.get(card);
        if live.zone != Zone::Graveyard || moving.iter().any(|&(seen, _)| seen == card) {
            continue;
        }
        moving.push((card, live.zone_change_count));
    }
    if moving.is_empty() {
        return;
    }
    let events = moving
        .iter()
        .map(|&(card, _)| ProposedEvent::zone_change(card, Zone::Exile))
        .collect();
    if event::try_propose_and_commit_batch(state, events).is_err() {
        return;
    }
    // The link names the Pit as it is now; a Pit that left (even during the
    // batch) is a new object whose ability has no exiled cards.
    let Some(link) = live_ability_source(ctx, state) else {
        return;
    };
    for (card, before) in moving {
        let after = state.objects.get(card);
        if after.zone == Zone::Exile
            && before.checked_add(1) == Some(after.zone_change_count)
            && state.exile.contains(&card)
        {
            state.objects.get_mut(card).v4.exiled_by = Some(link);
        }
    }
}

/// Pit of Offerings' "{T}: Add one mana of any of the exiled cards'
/// colors" for `color`: some card in exile is linked to this exact
/// incarnation of `source` and has that color. Non-allocating: flat-action
/// validation reaches it.
pub(crate) fn exiled_with_source_has_color(
    state: &GameState,
    source: ObjectId,
    color: ManaColor,
) -> bool {
    if color == ManaColor::C {
        return false;
    }
    let Some(live) = state.objects.try_get(source) else {
        return false;
    };
    let link = ObjectLinkV4 {
        object: source,
        zone_change_count: live.zone_change_count,
    };
    let wanted = crate::card_def::mana_color_mask(color);
    state.exile.iter().any(|&card| {
        state.objects.try_get(card).is_some_and(|exiled| {
            exiled.zone == Zone::Exile
                && exiled.v4.exiled_by == Some(link)
                && crate::engine::object_color_mask(state, card) & wanted != 0
        })
    })
}

/// The live permanent `card` is currently exiled with, if it is a card in
/// exile linked to a Pit of Offerings' entry trigger.
pub fn exiled_with_pit(state: &GameState, card: ObjectId) -> Option<ObjectId> {
    let live = state.objects.try_get(card)?;
    let link = live.v4.exiled_by?;
    let source = state.objects.try_get(link.object)?;
    (live.zone == Zone::Exile
        && source.zone_change_count == link.zone_change_count
        && crate::card_def::CARD_DEFS[source.card_def as usize].name == PIT)
        .then_some(link.object)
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
