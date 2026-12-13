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
//!   as the next turn begins. When another "dies" replacement also applies,
//!   such as an opposing Head of the Hunt's exile-and-Wolf, the dying
//!   permanent's controller chooses which one applies (616.1): the December
//!   graveyard-replacement menu (`event::popular_exile_v1`) computes its plain
//!   "Exile" outcome through the e5a hook that runs this record.
//! - Momo, Friendly Flier: flying. Its static ability reduces the generic
//!   cost of the first non-Lemur creature spell with flying its controller
//!   casts during each of their turns by {1} (`spell_cost_reduction`, read
//!   by every spell cost quote). Whether a spell is the first is game
//!   history: every such spell the active player casts is recorded as the
//!   cast completes (`note_cast`), whether or not a Momo was around, so a
//!   flier cast before Momo entered uses up that turn's discount. Its
//!   trigger (`TriggerV1::AnotherControlledCreatureWithFlyingEnters`)
//!   gives Momo +1/+1 until end of turn whenever another creature its
//!   controller controls enters with flying.
//! - Nurturing Pixie: flying. Its entry trigger targets up to one
//!   non-Faerie, nonland permanent its controller controls
//!   (`TargetV1::UpToOneControlledNonFaerieNonlandPermanent`) and returns it
//!   to its owner's hand; if that move happened, the Pixie that put the
//!   trigger on the stack gets a +1/+1 counter if it is still on the
//!   battlefield.
//! - Starfield Shepherd: flying. Its entry trigger searches its
//!   controller's library for a basic Plains card or a creature card with
//!   mana value 1 or less, reveals it and puts it into their hand, then
//!   shuffles (`LibraryCardFilter::BasicLandSubtypeOrCreatureManaValueAtMostV1`;
//!   a stated quality, so the search may fail to find). Warp {1}{W} is the
//!   shared warp alternative cost and end-step exile.
//! - Steamcore Scholar: flying, vigilance. Its entry trigger draws two
//!   cards, then its controller discards two cards unless they discard an
//!   instant or sorcery card or a creature card with flying
//!   (`EffectOp::DiscardMatchingCardOrCardsV1`, Thirst for Discovery's
//!   discard with a card filter: a private choice of zero or one matching
//!   card from the exact hand, else an ordinary two-card discard).
//! - The Naked Time: a Saga. I searches for a basic Mountain card and puts
//!   it onto the battlefield tapped, then shuffles. II registers First Day
//!   of Class's "whenever a creature you control enters this turn, put a
//!   +1/+1 counter on it and it gains haste until end of turn" delayed
//!   trigger (`eternal_pauper_e8b_v1`), owned by this Saga
//!   (`delayed_effect_matches`). III makes its controller sacrifice a land.

use crate::card_def::{
    AltCostCondition, CardDef, CardType, Keywords, OptionalAdditionalCostDef, Subtype, TargetSpec,
    CARD_DEFS,
};
use crate::effect::CreatureSacrificeFilter;
use crate::effect::{
    EffectCond, EffectContinuation, EffectObjectBinding, EffectOp, ExecCtx, LibraryCardFilter,
    PlayerRef, TargetRef,
};
use crate::eternal_cards_v1::e3::E3ChoiceV1;
use crate::eternal_cards_v1::{EternalOpV1, EternalTriggerV1};
use crate::eternal_pauper_e8b_v1::E8bOpV1;
use crate::event::{self, CommittedEvent, ProposedEvent, ZoneChangeProposed};
use crate::ids::{ObjectId, PlayerId, StackItemId};
use crate::standard_cards_v1::{StandardOpV1, StandardTargetV1, StandardTriggerV1};
use crate::state::{CastMethodV4, GameState, ObjectLinkV4, StackItemKind, Step, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW13V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// Daydream's exile and return.
    DaydreamV1,
    /// Torch the Tower's damage and its exile-instead record.
    TorchTheTowerDamageV1,
    /// Nurturing Pixie's return and its +1/+1 counter.
    NurturingPixieReturnV1,
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match self {
            OpV1::DaydreamV1 | OpV1::TorchTheTowerDamageV1 | OpV1::NurturingPixieReturnV1 => false,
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
        OpV1::DaydreamV1 | OpV1::TorchTheTowerDamageV1 | OpV1::NurturingPixieReturnV1 => {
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
        OpV1::NurturingPixieReturnV1 => pixie_resolve(ctx, state),
    }
}

// ---- Triggers --------------------------------------------------------------------------

const MOMO: &str = "Momo, Friendly Flier";
const PIXIE: &str = "Nurturing Pixie";
const SHEPHERD: &str = "Starfield Shepherd";
const SCHOLAR: &str = "Steamcore Scholar";
const NAKED_TIME: &str = "The Naked Time";

/// Trigger conditions owned by this lane, carried as
/// `EternalTriggerV1::PopularW13V1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerV1 {
    /// Momo, Friendly Flier: "Whenever another creature you control with
    /// flying enters". The entrant's characteristics are read as it is on
    /// the battlefield; a creature entering together with Momo counts.
    AnotherControlledCreatureWithFlyingEnters,
}

const fn condition(kind: TriggerV1) -> TriggerCondition {
    TriggerCondition::StandardV1(StandardTriggerV1::EternalV1(
        EternalTriggerV1::PopularW13V1(kind),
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

/// Momo: "Momo gets +1/+1 until end of turn." Bound to the Momo
/// incarnation that triggered.
fn momo_pump() -> EffectOp {
    EffectOp::BindTemporaryBoostToTriggerSource {
        power: 1,
        toughness: 1,
    }
}

/// Nurturing Pixie: "return up to one target non-Faerie, nonland permanent
/// you control to its owner's hand. If a permanent was returned this way,
/// put a +1/+1 counter on this creature."
fn pixie_return() -> EffectOp {
    op(OpV1::NurturingPixieReturnV1)
}

/// Starfield Shepherd: "search your library for a basic Plains card or a
/// creature card with mana value 1 or less, reveal it, put it into your
/// hand, then shuffle."
fn shepherd_search() -> EffectOp {
    EffectOp::SearchLibraryToHand {
        player: PlayerRef::Controller,
        filter: LibraryCardFilter::BasicLandSubtypeOrCreatureManaValueAtMostV1(Subtype::Plains, 1),
    }
}

/// Warp: "Exile this creature at the beginning of the next end step."
fn warp_exile() -> EffectOp {
    EffectOp::BindWarpExileToTriggerSource
}

/// Steamcore Scholar: "When this creature enters, draw two cards. Then
/// discard two cards unless you discard an instant or sorcery card or a
/// creature card with flying."
fn scholar_draw_then_discard() -> EffectOp {
    EffectOp::Sequence(vec![
        EffectOp::DrawCards {
            player: PlayerRef::Controller,
            count: 2,
        },
        EffectOp::DiscardMatchingCardOrCardsV1 {
            player: PlayerRef::Controller,
            filter: LibraryCardFilter::InstantSorceryOrFlyingCreatureCardV1,
            otherwise: 2,
        },
    ])
}

const MOMO_TRIGGERS: [TriggeredAbilityDef; 1] = [triggered(
    condition(TriggerV1::AnotherControlledCreatureWithFlyingEnters),
    momo_pump,
)];

const PIXIE_TRIGGERS: [TriggeredAbilityDef; 1] = [triggered(TriggerCondition::Etb, pixie_return)];

const SHEPHERD_TRIGGERS: [TriggeredAbilityDef; 2] = [
    triggered(TriggerCondition::Etb, shepherd_search),
    triggered(TriggerCondition::BeginningEndStepAfterWarp, warp_exile),
];

const SCHOLAR_TRIGGERS: [TriggeredAbilityDef; 1] =
    [triggered(TriggerCondition::Etb, scholar_draw_then_discard)];

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        MOMO => &MOMO_TRIGGERS,
        PIXIE => &PIXIE_TRIGGERS,
        SHEPHERD => &SHEPHERD_TRIGGERS,
        SCHOLAR => &SCHOLAR_TRIGGERS,
        _ => &[],
    }
}

/// Delayed triggers owned by this lane's cards: The Naked Time's chapter II
/// trigger is First Day of Class's, created by this Saga.
pub(crate) fn delayed_effect_matches(name: &str, effect: &EffectOp) -> bool {
    name == NAKED_TIME
        && matches!(
            effect,
            EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::E8bV1(
                E8bOpV1::FirstDayCounterV1 { .. }
            )))
        )
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    match name {
        PIXIE if *effect == pixie_return() => Some(PIXIE_TARGET),
        _ => None,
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
        TriggerV1::AnotherControlledCreatureWithFlyingEnters => {
            let Some(entrant) = crate::trigger::battlefield_entry_object(&events[index]) else {
                return false;
            };
            let (Some(momo), Some(live)) = (
                state.objects.try_get(source),
                state.objects.try_get(entrant),
            ) else {
                return false;
            };
            entrant != source
                && live.controller == momo.controller
                && crate::engine::object_has_type(state, entrant, CardType::Creature)
                && crate::engine::has_effective_keyword(state, entrant, Keywords::FLYING)
        }
    }
}

// ---- Targets ---------------------------------------------------------------------------

/// Target filters owned by this lane, carried as
/// `StandardTargetV1::PopularW13V1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetV1 {
    /// Nurturing Pixie: "up to one target non-Faerie, nonland permanent you
    /// control". Not "another": a Pixie that stopped being a Faerie could
    /// target itself.
    UpToOneControlledNonFaerieNonlandPermanent,
}

impl TargetV1 {
    pub(crate) const fn spec(self) -> TargetSpec {
        TargetSpec::StandardV1(StandardTargetV1::PopularW13V1(self))
    }

    /// How many targets this filter takes, and how many at least.
    pub(crate) fn counts(self) -> (u8, u8) {
        match self {
            Self::UpToOneControlledNonFaerieNonlandPermanent => (1, 0),
        }
    }

    pub(crate) fn zone(self) -> Zone {
        match self {
            Self::UpToOneControlledNonFaerieNonlandPermanent => Zone::Battlefield,
        }
    }

    pub(crate) fn matches(self, controller: PlayerId, object: ObjectId, state: &GameState) -> bool {
        let Some(live) = state.objects.try_get(object) else {
            return false;
        };
        match self {
            Self::UpToOneControlledNonFaerieNonlandPermanent => {
                live.zone == Zone::Battlefield
                    && live.controller == controller
                    && state.players[controller.index()]
                        .battlefield
                        .contains(&object)
                    && !crate::engine::object_has_type(state, object, CardType::Land)
                    && !crate::engine::has_effective_subtype(state, object, Subtype::Faerie)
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
        state.players[controller.index()]
            .battlefield
            .iter()
            .copied()
            .filter(|&object| !prefix.contains(&Target::Object(object)))
            .filter(|&object| self.matches(controller, object, state))
            .map(Target::Object)
            .collect()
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

/// The turn in which its active player cast a non-Lemur creature spell
/// with flying (Momo, Friendly Flier).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FlierCastV1 {
    pub turn: u32,
    pub active_player: PlayerId,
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
    /// Momo, Friendly Flier: the active player has cast a non-Lemur
    /// creature spell with flying during this turn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    flier_cast: Option<FlierCastV1>,
}

impl StateV1 {
    pub(crate) fn is_empty(&self) -> bool {
        self.torched.is_empty() && self.returning.is_none() && self.flier_cast.is_none()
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

/// Each turn begins with no Torch the Tower record and no spell cast for
/// Momo's count: "this turn" and "during each of your turns" have ended.
pub(crate) fn begin_turn(state: &mut GameState, _player: PlayerId) {
    if read_state(state).is_some_and(|lane| !lane.torched.is_empty()) {
        state_mut(state).torched.clear();
    }
    if read_state(state).is_some_and(|lane| lane.flier_cast.is_some()) {
        state_mut(state).flier_cast = None;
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

/// The battlefield incarnation that put the resolving ability on the stack,
/// if it is still there ("this creature").
fn live_ability_source(ctx: &ExecCtx, state: &GameState) -> Option<ObjectId> {
    let live = state.objects.try_get(ctx.source)?;
    if live.zone != Zone::Battlefield
        || !state.players[live.controller.index()]
            .battlefield
            .contains(&ctx.source)
    {
        return None;
    }
    let contract = ctx.ability_source_contract?;
    (contract.source == ctx.source && contract.zone_change_count == live.zone_change_count)
        .then_some(ctx.source)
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

// ---- Momo, Friendly Flier ---------------------------------------------------------------

/// Whether a spell cast from `def` by `method` (spell mode `mode`) is a
/// non-Lemur creature spell with flying. An Omen, Adventure or bestowed
/// spell is not a creature spell, and a face-down (disguised) spell has no
/// flying and no creature types; a changeling is a Lemur.
pub(crate) fn non_lemur_flying_creature_spell(
    def: &CardDef,
    method: CastMethodV4,
    mode: u8,
) -> bool {
    let other_form = matches!(method, CastMethodV4::Omen | CastMethodV4::Bestow)
        || (method == CastMethodV4::Escape
            && mode == 1
            && crate::engine::escape_supports_second_form_v1(def));
    let face_down = method == CastMethodV4::Alternative
        && def
            .alt_cost
            .is_some_and(|alt| alt.condition == AltCostCondition::DisguiseFromHand);
    !other_form
        && !face_down
        && def.has_type(CardType::Creature)
        && def.keywords.has(Keywords::FLYING)
        && !def.changeling
        && !def
            .subtypes
            .iter()
            .any(|subtype| subtype.same_subtype_as(Subtype::Lemur))
}

/// Whether the active player has cast a non-Lemur creature spell with
/// flying during this turn.
fn flier_cast_this_turn(state: &GameState) -> bool {
    let (turn, active_player) = state.turn_id_v1();
    read_state(state)
        .and_then(|lane| lane.flier_cast)
        .is_some_and(|cast| cast.turn == turn && cast.active_player == active_player)
}

/// Momo, Friendly Flier: "The first non-Lemur creature spell with flying
/// you cast during each of your turns costs {1} less to cast." The generic
/// reduction for a spell `player` is casting from `definition` by `method`:
/// {1} for each Momo they control whose abilities apply, during their own
/// turn, while they have cast no such spell yet this turn.
pub(crate) fn spell_cost_reduction(
    state: &GameState,
    definition: &CardDef,
    method: CastMethodV4,
    mode: u8,
    player: PlayerId,
) -> u32 {
    if player != state.active_player
        || !non_lemur_flying_creature_spell(definition, method, mode)
        || flier_cast_this_turn(state)
    {
        return 0;
    }
    let momos = crate::eternal_legacy_e9a_v1::active_permanents(state, MOMO, Some(player)).count();
    u32::try_from(momos).unwrap_or(u32::MAX)
}

/// Records a completed cast: a non-Lemur creature spell with flying the
/// active player cast spends their turn's Momo discount, whether or not a
/// Momo was on the battlefield.
pub(crate) fn note_cast(state: &mut GameState, stack_item: StackItemId) {
    let Some(item) = state
        .stack
        .iter()
        .find(|item| item.v4.stack_item_id == stack_item && item.kind == StackItemKind::Spell)
    else {
        return;
    };
    if item.controller != state.active_player {
        return;
    }
    let Some(live) = state.objects.try_get(item.source) else {
        return;
    };
    let Some(def) = CARD_DEFS.get(usize::from(live.card_def)) else {
        return;
    };
    let method = item.v4.cast_method.unwrap_or(CastMethodV4::Normal);
    if live.v4.face_down_v1.is_some()
        || !non_lemur_flying_creature_spell(def, method, item.mode_chosen)
        || flier_cast_this_turn(state)
    {
        return;
    }
    let (turn, active_player) = state.turn_id_v1();
    state_mut(state).flier_cast = Some(FlierCastV1 {
        turn,
        active_player,
    });
}

// ---- Nurturing Pixie -------------------------------------------------------------------

const PIXIE_TARGET: TargetSpec = TargetV1::UpToOneControlledNonFaerieNonlandPermanent.spec();

fn pixie_resolve(ctx: &ExecCtx, state: &mut GameState) {
    // "Up to one target": with no target chosen, or its only target gone,
    // nothing is returned and no counter is put.
    let Some(permanent) = legal_object_target(ctx, state, 0, PIXIE_TARGET) else {
        return;
    };
    let start = state.engine.event_history.len();
    if event::try_propose_and_commit(state, ProposedEvent::zone_change(permanent, Zone::Hand))
        .is_err()
        || stopped(state)
    {
        return;
    }
    // "If a permanent was returned this way": it moved from the battlefield
    // to its owner's hand (a token too, before it ceases to exist).
    let returned = state
        .engine
        .event_history
        .get_range_v2(start..)
        .map(|events| {
            events.iter().any(|committed| {
                matches!(
                    committed,
                    CommittedEvent::ZoneChange {
                        object,
                        from: Zone::Battlefield,
                        to: Zone::Hand,
                        ..
                    } if *object == permanent
                )
            })
        })
        .unwrap_or(false);
    if !returned {
        return;
    }
    // "Put a +1/+1 counter on this creature": the Pixie incarnation whose
    // trigger this is, if it is still on the battlefield.
    let Some(pixie) = live_ability_source(ctx, state) else {
        return;
    };
    if event::add_plus_one_counters(state, pixie, ctx.controller, 1).is_err() {
        state.engine.halted = Some((
            crate::engine::UnsupportedMechanic::InvalidEffectContinuation,
            ctx.source,
        ));
    }
}

// ---- The Naked Time --------------------------------------------------------------------

/// The Naked Time, chapter I: "Search your library for a basic Mountain
/// card, put it onto the battlefield tapped, then shuffle."
pub fn naked_time_one() -> EffectOp {
    EffectOp::SearchLibraryToBattlefieldTapped {
        player: PlayerRef::Controller,
        filter: LibraryCardFilter::BasicLandWithAnySubtype([Subtype::Mountain; 3]),
    }
}

/// The Naked Time, chapter II: "Whenever a creature you control enters this
/// turn, put a +1/+1 counter on it and it gains haste until end of turn."
/// First Day of Class's delayed trigger: it lasts the rest of this turn,
/// whatever happens to the Saga, and its controller is the chapter
/// ability's.
pub fn naked_time_two() -> EffectOp {
    EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::E8bV1(
        E8bOpV1::FirstDayOfClassV1,
    )))
}

/// The Naked Time, chapter III: "Sacrifice a land." Its controller chooses
/// one of their lands; with none, nothing happens.
pub fn naked_time_three() -> EffectOp {
    EffectOp::SacrificeCreature {
        player: PlayerRef::Controller,
        filter: CreatureSacrificeFilter::PermanentType(CardType::Land),
    }
}
