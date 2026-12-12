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
//! - Feed the Cycle: "forage or pay {B}" is a choice between three
//!   additional costs (exile three cards from your graveyard, sacrifice a
//!   Food, pay {B}), announced with the spell (601.2b). As for Bone Shards
//!   (`eternal_cost_choice_v1`), the choice is carried as the spell's three
//!   modes, which share the target and the program; a mode whose cost can't
//!   be paid is not offered.
//! - Nowhere to Run: a flash enchantment whose entry trigger gives target
//!   creature an opponent controls -3/-3 until end of turn. While it is on
//!   the battlefield, creatures its controller's opponent controls can be
//!   targeted as though they didn't have hexproof (also "hexproof from",
//!   702.11e), checked at the engine's one targeting gate and the
//!   hexproof-from helpers, and their ward abilities don't trigger (the ward
//!   triggers are dropped as `trigger::triggers_from_events` collects them).
//! - Georgiou, Terran Emperor: its controller doesn't lose for having 0 or
//!   less life (704.5a only; an empty-library draw or poison still loses),
//!   checked by both state-based-action passes. Its end-step trigger loses 3
//!   life, draws a card, then reads its controller's life as it resolves and
//!   creates ten 1/1 red Officer tokens if it is 0 or less.

use crate::card_def::{
    CardType, CostComponent, DynamicValueDef, Keywords, PermanentFilter, Subtype, TargetSpec,
};
use crate::effect::{
    CreatureSacrificeFilter, EffectContinuation, EffectObjectBinding, EffectOp, ExecCtx, ObjectRef,
    PlayerRef, TargetRef,
};
use crate::eternal_cards_v1::e3::E3ChoiceV1;
use crate::eternal_cards_v1::{EternalOpV1, EternalTriggerV1};
use crate::event::{self, CommittedEvent, ProposedEvent};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{Cost, ManaColor, Pip};
use crate::standard_cards_v1::{StandardOpV1, StandardTargetV1, StandardTriggerV1};
use crate::state::{GameState, ObjectLinkV4, StackTargetContractV4, Target, Zone};
use crate::trigger::{PendingTrigger, TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

const NIVAR: &str = "Ni'Var Science Academy";
const PIT: &str = "Pit of Offerings";
const FEED_THE_CYCLE: &str = "Feed the Cycle";
const NOWHERE_TO_RUN: &str = "Nowhere to Run";
const GEORGIOU: &str = "Georgiou, Terran Emperor";

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW15V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// Pit of Offerings' entry trigger: exile every still-legal target card
    /// from its graveyard in one batch and link the exiled cards to the
    /// resolving Pit, if it is still the battlefield incarnation that
    /// triggered.
    ExileTargetCardsLinkedToSource,
    /// Georgiou, Terran Emperor's end-step trigger, after its life loss and
    /// draw: "Then if your life total is 0 or less, create ten 1/1 red
    /// Officer creature tokens." The life total is read as this runs.
    OfficersIfLifeAtMostZero,
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match *self {
            OpV1::ExileTargetCardsLinkedToSource | OpV1::OfficersIfLifeAtMostZero => false,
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
        OpV1::OfficersIfLifeAtMostZero => officers_if_life_at_most_zero(ctx, state),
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

// ---- Feed the Cycle ---------------------------------------------------------------

/// Forage, the first way: "exile three cards from your graveyard".
const FORAGE_EXILE_THREE: &[CostComponent] = &[CostComponent::ExileOtherCardsFromOwnGraveyard(3)];
/// Forage, the second way: "sacrifice a Food".
const FORAGE_SACRIFICE_FOOD: &[CostComponent] = &[CostComponent::SacrificeControlled {
    count: 1,
    filter: PermanentFilter::WithSubtypeV1(Subtype::Food),
}];
/// "Pay {B}."
const PAY_B: &[CostComponent] = &[CostComponent::Mana(Cost {
    pips: &[Pip::Colored(ManaColor::B)],
    generic: 0,
    x_count: 0,
})];
/// Feed the Cycle's additional costs, one per mode in this order.
const FEED_THE_CYCLE_COSTS: &[&[CostComponent]] =
    &[FORAGE_EXILE_THREE, FORAGE_SACRIFICE_FOOD, PAY_B];

/// "Destroy target creature or planeswalker." Each of Feed the Cycle's
/// three modes (one per additional cost) resolves this program.
pub fn feed_the_cycle() -> EffectOp {
    EffectOp::DestroyObject {
        object: ObjectRef::Target(0),
    }
}

/// The additional costs `name` chooses between, one per mode, for
/// `eternal_cost_choice_v1`.
pub(crate) fn additional_cost_choices(name: &str) -> Option<&'static [&'static [CostComponent]]> {
    (name == FEED_THE_CYCLE).then_some(FEED_THE_CYCLE_COSTS)
}

/// The words a human prompt shows for one of this lane's additional costs.
pub(crate) fn cost_choice_words(cost: &[CostComponent]) -> Option<&'static str> {
    if cost == FORAGE_EXILE_THREE {
        Some("exile three cards from your graveyard (forage)")
    } else if cost == FORAGE_SACRIFICE_FOOD {
        Some("sacrifice a Food (forage)")
    } else if cost == PAY_B {
        Some("pay {B}")
    } else {
        None
    }
}

// ---- Nowhere to Run ---------------------------------------------------------------

/// "When this enchantment enters, target creature an opponent controls gets
/// -3/-3 until end of turn."
fn nowhere_to_run_entry() -> EffectOp {
    EffectOp::PumpTargetUntilEndOfTurnDynamic {
        target: TargetRef::Target(0),
        power: DynamicValueDef::Fixed(-3),
        toughness: DynamicValueDef::Fixed(-3),
    }
}

/// Whether `player` controls a battlefield permanent named `name` whose
/// printed abilities apply.
fn controls_active(state: &GameState, player: crate::ids::PlayerId, name: &str) -> bool {
    state.players[player.index()]
        .battlefield
        .iter()
        .any(|&object| {
            state.objects.get(object).controller == player
                && crate::eternal_legacy_e9a_v1::active_named(state, object, name)
                && !crate::eternal_e5a_v1::phasing::phased_out(state, object)
        })
}

/// Whether `object` is one of "creatures your opponents control" for some
/// Nowhere to Run: a creature on the battlefield whose controller's
/// opponent controls an active Nowhere to Run.
fn nowhere_to_run_covers(state: &GameState, object: ObjectId) -> bool {
    state.objects.try_get(object).is_some_and(|live| {
        live.zone == Zone::Battlefield
            && crate::engine::object_has_type(state, object, CardType::Creature)
            && controls_active(state, live.controller.opponent(), NOWHERE_TO_RUN)
    })
}

/// Nowhere to Run: "Creatures your opponents control can be the targets of
/// spells and abilities as though they didn't have hexproof." This also
/// covers hexproof from a quality (702.11e). In a two-player game the only
/// player whose targeting hexproof restricts is that opponent, so the
/// answer doesn't depend on who targets.
pub(crate) fn targetable_despite_hexproof(state: &GameState, object: ObjectId) -> bool {
    nowhere_to_run_covers(state, object)
}

/// Nowhere to Run: "Ward abilities of those creatures don't trigger." Whether
/// `trigger` is a ward trigger of such a creature, read as the targeting
/// event is collected.
pub(crate) fn ward_suppressed(state: &GameState, trigger: &PendingTrigger) -> bool {
    let ward_target = match &trigger.effect {
        EffectOp::CounterUnlessPaysGeneric { ward_target, .. }
        | EffectOp::CounterUnlessCollectsEvidence { ward_target, .. }
        | EffectOp::CounterUnlessDiscardsCard { ward_target, .. }
        | EffectOp::CounterUnlessPaysLife { ward_target, .. }
        | EffectOp::CounterUnlessPaysLifeWithChoice { ward_target, .. } => ward_target,
        EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::PopularW08V1(
            crate::popular_w08_v1::OpV1::WaterbendWard { ward_target, .. },
        ))) => ward_target,
        _ => return false,
    };
    let StackTargetContractV4::Object {
        object,
        zone_change_count,
        ..
    } = *ward_target
    else {
        return false;
    };
    object == trigger.source
        && state
            .objects
            .try_get(object)
            .is_some_and(|live| live.zone_change_count == zone_change_count)
        && nowhere_to_run_covers(state, object)
}

// ---- Georgiou, Terran Emperor -----------------------------------------------------

/// "At the beginning of your end step, you lose 3 life and draw a card. Then
/// if your life total is 0 or less, create ten 1/1 red Officer creature
/// tokens."
fn georgiou_end_step() -> EffectOp {
    EffectOp::Sequence(vec![
        EffectOp::LoseLife {
            player: PlayerRef::Controller,
            amount: 3,
        },
        EffectOp::DrawCards {
            player: PlayerRef::Controller,
            count: 1,
        },
        op(OpV1::OfficersIfLifeAtMostZero),
    ])
}

fn officers_if_life_at_most_zero(ctx: &ExecCtx, state: &mut GameState) {
    if state.players[ctx.controller.index()].life > 0 {
        return;
    }
    let token_def = crate::card_def::card_id_by_name("Officer Token")
        .expect("Officer Token is a registered token");
    crate::effect::execute(
        &EffectOp::CreateTokensDynamic {
            token_def,
            controller: PlayerRef::Controller,
            count: DynamicValueDef::Fixed(10),
            tapped: false,
        },
        ctx,
        state,
    );
}

/// Georgiou, Terran Emperor: "You don't lose the game for having 0 or less
/// life." Only the 704.5a state-based action reads this.
pub(crate) fn ignores_zero_life_loss(state: &GameState, player: crate::ids::PlayerId) -> bool {
    controls_active(state, player, GEORGIOU)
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
const NOWHERE_TO_RUN_TRIGGERS: [TriggeredAbilityDef; 1] =
    [triggered(TriggerCondition::Etb, nowhere_to_run_entry)];
const GEORGIOU_TRIGGERS: [TriggeredAbilityDef; 1] = [triggered(
    TriggerCondition::BeginningControllerEndStep,
    georgiou_end_step,
)];

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        NIVAR => &NIVAR_TRIGGERS,
        PIT => &PIT_TRIGGERS,
        NOWHERE_TO_RUN => &NOWHERE_TO_RUN_TRIGGERS,
        GEORGIOU => &GEORGIOU_TRIGGERS,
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
        NOWHERE_TO_RUN if *effect == nowhere_to_run_entry() => {
            Some(TargetSpec::OpponentControlledCreature)
        }
        GEORGIOU if *effect == georgiou_end_step() => Some(TargetSpec::None),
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
