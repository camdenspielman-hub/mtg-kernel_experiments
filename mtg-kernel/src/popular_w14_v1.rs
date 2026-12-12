//! Card programs, triggers and choices for the December 2026 Standard
//! top-10 lane w14: Jund Sacrifice.
//! Cards: Biotech Specialist, Greedy Freebooter, Lively Dirge, Obsessive Pursuit, Q, Stacking the Deck, Smaug the Magnificent, The Sackville-Bagginses, Umbral Collar Zealot, Witherbloom Charm, Chandra, Spark Hunter, Wolverine, Fierce Fighter, Test of Courage, Lander Token, Vehicle Token.
//!
//! The build-time hooks are in `build_popular_w14_v1.rs`. Leaf ops and
//! choices are appended to the enums below, never reordered.
//!
//! Umbral Collar Zealot, the Vehicle token and the Lander token have only
//! activated abilities (`build_popular_w14_v1::activated_ability_recipes_for`).
//!
//! "Whenever you sacrifice an artifact" (Biotech Specialist), "whenever you
//! sacrifice a token" (The Sackville-Bagginses) and "the number of
//! permanents you've sacrificed this turn" (Obsessive Pursuit) read
//! `StateV1::sacrifices`, which `event::log_sacrifice_owned` fills through
//! `note_sacrifice` while each sacrificed permanent is still on the
//! battlefield: its controller, whether it was an artifact and whether it
//! was a token (last-known information).
//!
//! Lively Dirge (Spree) is one printed mode per legal mode set, as Three
//! Steps Ahead is in lane w06: the search alone (`+{1}`), the return alone
//! (`+{2}`) and both (`+{3}`), with the surcharges in `spree_generic`. The
//! return chooses its cards as the spell resolves, one at a time, so the
//! second card offered always fits the total mana value left.

use crate::card_def::{CardType, DynamicValueDef, Keywords, Subtype, TargetSpec, CARD_DEFS};
use crate::effect::{
    EffectContinuation, EffectFrame, EffectObjectBinding, EffectOp, ExecCtx, LibraryCardFilter,
    LibrarySearchDestinationV1, ObjectRef, PlayerRef, TargetRef,
};
use crate::eternal_cards_v1::e3::{self, E3ChoiceKindV1, E3ChoiceV1};
use crate::eternal_cards_v1::{EternalOpV1, EternalTriggerV1};
use crate::eternal_legacy_e9a_v1::TurnV1;
use crate::event::{self, CommittedEvent, ProposedEvent};
use crate::ids::{ObjectId, PlayerId};
use crate::standard_cards_v1::{StandardOpV1, StandardTriggerV1};
use crate::state::{GameState, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

const GREEDY_FREEBOOTER: &str = "Greedy Freebooter";
const SMAUG: &str = "Smaug the Magnificent";
const BIOTECH: &str = "Biotech Specialist";
const SACKVILLE: &str = "The Sackville-Bagginses";
const PURSUIT: &str = "Obsessive Pursuit";
const TREASURE_TOKEN: &str = "Treasure Token";
const LANDER_TOKEN: &str = "Lander Token";
const CLUE_TOKEN: &str = "Clue Token";
const LIVELY_DIRGE: &str = "Lively Dirge";
/// Lively Dirge: "total mana value 4 or less".
const DIRGE_TOTAL_MANA_VALUE: u16 = 4;

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW14V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// Witherbloom Charm's first mode: "You may sacrifice a permanent. If
    /// you do, draw two cards."
    WitherbloomSacrifice,
    /// Witherbloom Charm's third mode: "Destroy target nonland permanent
    /// with mana value 2 or less", for the announced incarnation only.
    DestroyTarget,
    /// The Sackville-Bagginses' entry: "you may sacrifice another creature
    /// or artifact. If you do, draw a card and create a Treasure token."
    SackvilleSacrifice,
    /// Obsessive Pursuit's attack trigger: "put X +1/+1 counters on target
    /// attacking creature, where X is the number of permanents you've
    /// sacrificed this turn. If X is three or more, that creature gains
    /// lifelink until end of turn."
    PursuitCounters,
    /// Lively Dirge's second mode: "Return up to two creature cards with
    /// total mana value 4 or less from your graveyard to the battlefield."
    DirgeReturn,
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match self {
            Self::WitherbloomSacrifice | Self::SackvilleSacrifice | Self::DirgeReturn => true,
            Self::DestroyTarget | Self::PursuitCounters => false,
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
        OpV1::SackvilleSacrifice => Ok(offer_sackville_sacrifice(state, continuation, path)),
        OpV1::DirgeReturn => Ok(offer_dirge_first(state, continuation, path)),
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
        OpV1::PursuitCounters => pursuit_counters(ctx, state),
        // The choices run in `drive`.
        OpV1::WitherbloomSacrifice | OpV1::SackvilleSacrifice | OpV1::DirgeReturn => {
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

/// Every permanent `player` controls, whoever owns it, that `eligible`
/// accepts.
fn controlled_permanents(
    state: &GameState,
    player: PlayerId,
    eligible: impl Fn(ObjectId) -> bool,
) -> Vec<EffectObjectBinding> {
    crate::eternal_legacy_e9a_v1::battlefield(state)
        .filter(|&object| state.objects.get(object).controller == player && eligible(object))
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
    let bindings = controlled_permanents(state, player, |_| true);
    offer_up_to_one(continuation, ChoiceV1::WitherbloomSacrifice, bindings, path)
}

/// Offers `bindings` to the controller as an optional choice of up to one
/// (a sacrifice, or a card to return). `false` when there is nothing to
/// offer.
fn offer_up_to_one(
    continuation: &mut EffectContinuation,
    kind: ChoiceV1,
    bindings: Vec<EffectObjectBinding>,
    path: Vec<u16>,
) -> bool {
    if bindings.is_empty() {
        return false;
    }
    let player = continuation.ctx.controller;
    let choice = E3ChoiceV1 {
        kind: E3ChoiceKindV1::PopularW14V1(kind),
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

/// Sacrifices one chosen permanent, logging the sacrifice first so
/// sacrifice triggers and counts see it. Whether it actually left: a
/// permanent a replacement keeps on the battlefield was not sacrificed; one
/// a replacement exiles instead still was.
fn sacrifice(state: &mut GameState, selected: EffectObjectBinding) -> bool {
    event::log_sacrifice(state, selected.object);
    event::propose_and_commit(
        state,
        ProposedEvent::zone_change(selected.object, Zone::Graveyard),
    );
    state.objects.try_get(selected.object).is_none_or(|live| {
        live.zone != Zone::Battlefield
            || live.zone_change_count != selected.expected_zone_change_count
    })
}

/// Whether a chosen binding is still the offered permanent, on the
/// battlefield under `player`'s control.
fn still_offered(
    state: &GameState,
    choice: &E3ChoiceV1,
    selected: EffectObjectBinding,
    player: PlayerId,
) -> bool {
    let live = state.objects.get(selected.object);
    choice.bindings.contains(&selected)
        && live.zone == Zone::Battlefield
        && live.zone_change_count == selected.expected_zone_change_count
        && live.controller == player
}

// ---- The Sackville-Bagginses --------------------------------------------------

/// "When The Sackville-Bagginses enter, you may sacrifice another creature
/// or artifact. If you do, draw a card and create a Treasure token."
pub fn sackville_enters() -> EffectOp {
    op(OpV1::SackvilleSacrifice)
}

fn creature_or_artifact(state: &GameState, object: ObjectId) -> bool {
    crate::engine::object_has_type(state, object, CardType::Creature)
        || crate::engine::object_has_type(state, object, CardType::Artifact)
}

/// Offers up to one other creature or artifact the controller controls.
/// `false` when there is none, so nothing is drawn or created.
fn offer_sackville_sacrifice(
    state: &GameState,
    continuation: &mut EffectContinuation,
    path: Vec<u16>,
) -> bool {
    let player = continuation.ctx.controller;
    let source = continuation.ctx.source;
    let bindings = controlled_permanents(state, player, |object| {
        object != source && creature_or_artifact(state, object)
    });
    offer_up_to_one(continuation, ChoiceV1::SackvilleSacrifice, bindings, path)
}

/// "Whenever you sacrifice a token, target opponent loses 1 life."
fn sackville_token_sacrificed() -> EffectOp {
    EffectOp::LoseLife {
        player: PlayerRef::Target(0),
        amount: 1,
    }
}

// ---- Biotech Specialist ---------------------------------------------------------

/// "When this creature enters, create a Lander token."
fn biotech_enters() -> EffectOp {
    EffectOp::CreateToken {
        token_def: crate::card_def::card_id_by_name(LANDER_TOKEN)
            .expect("Lander Token in CARD_DEFS"),
        controller: PlayerRef::Controller,
    }
}

/// "Whenever you sacrifice an artifact, this creature deals 2 damage to
/// target opponent."
fn biotech_artifact_sacrificed() -> EffectOp {
    EffectOp::DealDamage {
        target: TargetRef::Target(0),
        amount: 2,
    }
}

// ---- Obsessive Pursuit ------------------------------------------------------------

/// "When this enchantment enters and at the beginning of your upkeep, you
/// lose 1 life and create a Clue token."
fn pursuit_clue() -> EffectOp {
    EffectOp::Sequence(vec![
        EffectOp::LoseLife {
            player: PlayerRef::Controller,
            amount: 1,
        },
        EffectOp::CreateToken {
            token_def: crate::card_def::card_id_by_name(CLUE_TOKEN)
                .expect("Clue Token in CARD_DEFS"),
            controller: PlayerRef::Controller,
        },
    ])
}

/// "Whenever you attack, put X +1/+1 counters on target attacking
/// creature, ..."
fn pursuit_attack() -> EffectOp {
    op(OpV1::PursuitCounters)
}

/// X is counted as the ability resolves, so sacrifices made in response
/// count. Nothing happens if the target is gone or no longer attacking (it
/// is then an illegal target).
fn pursuit_counters(ctx: &ExecCtx, state: &mut GameState) {
    let Some(Target::Object(object)) = ctx.targets.first().copied() else {
        return;
    };
    if !ctx.target_incarnation_matches(0, state)
        || state.objects.get(object).zone != Zone::Battlefield
        || !crate::engine::object_has_type(state, object, CardType::Creature)
        || !state.engine.combat.attackers.contains(&object)
    {
        return;
    }
    let sacrificed = sacrificed_this_turn(state, ctx.controller);
    if sacrificed > 0 {
        let count = i32::try_from(sacrificed).unwrap_or(i32::MAX);
        if event::add_plus_one_counters(state, object, ctx.controller, count).is_err() {
            state.engine.halted = Some((
                crate::engine::UnsupportedMechanic::InvalidEffectContinuation,
                ctx.source,
            ));
            return;
        }
    }
    if sacrificed >= 3 {
        crate::effect::execute(
            &EffectOp::GrantKeywordTargetUntilEndOfTurn {
                object: ObjectRef::Target(0),
                keyword: Keywords::LIFELINK,
            },
            ctx,
            state,
        );
    }
}

// ---- Lively Dirge ------------------------------------------------------------------

/// "+ {1} — Search your library for a card, put it into your graveyard,
/// then shuffle." (Entomb's search: a nonempty library must give up a card.)
pub fn dirge_search() -> EffectOp {
    EffectOp::SearchLibraryCardsToDestination {
        player: PlayerRef::Controller,
        filter: LibraryCardFilter::AnyCard,
        max_targets: 1,
        destination: LibrarySearchDestinationV1::GraveyardV1,
    }
}

/// "+ {2} — Return up to two creature cards with total mana value 4 or
/// less from your graveyard to the battlefield."
pub fn dirge_return() -> EffectOp {
    op(OpV1::DirgeReturn)
}

/// Both modes, in printed order: the card the search puts into the
/// graveyard can be returned.
pub fn dirge_both() -> EffectOp {
    EffectOp::Sequence(vec![dirge_search(), dirge_return()])
}

/// Spree (702.172): the `+{N}` generic surcharge of each mode set of this
/// lane's Spree cards. Read by `standard_keywords_v1::spree_extra_generic`.
pub(crate) fn spree_generic(name: &str, mode: u8) -> Option<u8> {
    match name {
        // Search only, return only, both.
        LIVELY_DIRGE => [1, 2, 3].get(usize::from(mode)).copied(),
        _ => None,
    }
}

/// Whether `card` is a creature card in `player`'s graveyard, as
/// `TargetSpec::CreatureCardInOwnGraveyard` reads it (Grist is a creature
/// card there).
fn graveyard_creature_card(state: &GameState, player: PlayerId, card: ObjectId) -> bool {
    let Some(live) = state.objects.try_get(card) else {
        return false;
    };
    let Some(def) = CARD_DEFS.get(usize::from(live.card_def)) else {
        return false;
    };
    live.zone == Zone::Graveyard
        && live.owner == player
        && !live.v4.is_token
        && (def.has_type(CardType::Creature) || crate::eternal_cube_c9c_v1::is_grist_card(def.name))
}

/// The creature cards in `player`'s graveyard other than `except`, in
/// graveyard order, whose mana value is `budget` or less.
fn dirge_candidates(
    state: &GameState,
    player: PlayerId,
    except: Option<ObjectId>,
    budget: u16,
) -> Vec<EffectObjectBinding> {
    state.players[player.index()]
        .graveyard
        .iter()
        .copied()
        .filter(|&card| {
            Some(card) != except
                && graveyard_creature_card(state, player, card)
                && crate::engine::object_mana_value(state, card) <= budget
        })
        .map(|card| EffectObjectBinding {
            object: card,
            expected_zone: Zone::Graveyard,
            expected_zone_change_count: state.objects.get(card).zone_change_count,
        })
        .collect()
}

/// The mana value of `card` if it is still that creature card in
/// `player`'s graveyard and fits in `budget`.
fn dirge_card_value(
    state: &GameState,
    player: PlayerId,
    card: EffectObjectBinding,
    budget: u16,
) -> Option<u16> {
    let live = state.objects.try_get(card.object)?;
    (live.zone == Zone::Graveyard
        && live.zone_change_count == card.expected_zone_change_count
        && graveyard_creature_card(state, player, card.object))
    .then(|| crate::engine::object_mana_value(state, card.object))
    .filter(|&value| value <= budget)
}

/// Offers the first card: any creature card in the controller's graveyard
/// with mana value 4 or less. `false` when there is none, so nothing
/// returns.
fn offer_dirge_first(
    state: &GameState,
    continuation: &mut EffectContinuation,
    path: Vec<u16>,
) -> bool {
    let player = continuation.ctx.controller;
    let bindings = dirge_candidates(state, player, None, DIRGE_TOTAL_MANA_VALUE);
    offer_up_to_one(continuation, ChoiceV1::DirgeFirst, bindings, path)
}

/// Puts the chosen cards onto the battlefield at once, under the control of
/// the spell's controller (their owner).
fn dirge_return_cards(state: &mut GameState, player: PlayerId, cards: &[EffectObjectBinding]) {
    let events = cards
        .iter()
        .map(|card| ProposedEvent::zone_change_to_battlefield_under_controller(card.object, player))
        .collect::<Vec<_>>();
    if !events.is_empty() {
        event::propose_and_commit_batch(state, events);
    }
}

// ---- Sacrifice records ------------------------------------------------------------

/// One sacrifice, recorded while the permanent was still on the battlefield.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SacrificeV1 {
    pub object: ObjectId,
    /// The player who sacrificed it: its controller.
    pub controller: PlayerId,
    pub artifact: bool,
    pub token: bool,
}

/// Per-game state of this lane.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateV1 {
    /// This turn's sacrifices, in the order they were logged. A sacrifice
    /// in a later turn replaces the list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sacrifices: Option<(TurnV1, Vec<SacrificeV1>)>,
}

impl StateV1 {
    pub(crate) fn is_empty(&self) -> bool {
        self.sacrifices.is_none()
    }
}

/// This turn's recorded sacrifices.
fn sacrifices(state: &GameState) -> &[SacrificeV1] {
    state
        .eternal_v1
        .as_ref()
        .and_then(|eternal| eternal.popular_w14.sacrifices.as_ref())
        .filter(|(turn, _)| *turn == TurnV1::now(state))
        .map_or(&[][..], |(_, records)| records.as_slice())
}

/// Called by `event::log_sacrifice_owned` for every sacrifice, before the
/// permanent leaves the battlefield and before its `Sacrificed` marker is
/// logged, so the records and the markers stay in the same order.
pub(crate) fn note_sacrifice(state: &mut GameState, object: ObjectId) {
    let live = state.objects.get(object);
    let record = SacrificeV1 {
        object,
        controller: live.controller,
        artifact: crate::engine::object_has_type(state, object, CardType::Artifact),
        token: live.v4.is_token,
    };
    let turn = TurnV1::now(state);
    let slot = &mut state
        .eternal_v1
        .get_or_insert_with(Default::default)
        .popular_w14
        .sacrifices;
    match slot {
        Some((key, records)) if *key == turn => records.push(record),
        _ => *slot = Some((turn, vec![record])),
    }
}

/// "The number of permanents you've sacrificed this turn."
pub(crate) fn sacrificed_this_turn(state: &GameState, player: PlayerId) -> usize {
    sacrifices(state)
        .iter()
        .filter(|record| record.controller == player)
        .count()
}

/// The record of the `Sacrificed` marker at `events[index]`: the same
/// permanent's records are matched to its markers from the newest back.
fn sacrifice_record(
    state: &GameState,
    events: &[CommittedEvent],
    index: usize,
) -> Option<SacrificeV1> {
    let CommittedEvent::Sacrificed {
        object,
        controller_before,
        ..
    } = &events[index]
    else {
        return None;
    };
    let later = events[index + 1..]
        .iter()
        .filter(|event| matches!(event, CommittedEvent::Sacrificed { object: other, .. } if other == object))
        .count();
    sacrifices(state)
        .iter()
        .rev()
        .filter(|record| record.object == *object)
        .nth(later)
        .copied()
        .filter(|record| record.controller == *controller_before)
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

const BIOTECH_TRIGGERS: [TriggeredAbilityDef; 2] = [
    trigger(TriggerCondition::Etb, biotech_enters),
    trigger(
        condition(TriggerV1::YouSacrificeArtifact),
        biotech_artifact_sacrificed,
    ),
];

const SACKVILLE_TRIGGERS: [TriggeredAbilityDef; 2] = [
    trigger(TriggerCondition::Etb, sackville_enters),
    trigger(
        condition(TriggerV1::YouSacrificeToken),
        sackville_token_sacrificed,
    ),
];

const PURSUIT_TRIGGERS: [TriggeredAbilityDef; 3] = [
    trigger(TriggerCondition::Etb, pursuit_clue),
    trigger(
        TriggerCondition::BeginningOfUpkeep {
            controller_only: true,
        },
        pursuit_clue,
    ),
    trigger(TriggerCondition::ControllerAttacks, pursuit_attack),
];

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        GREEDY_FREEBOOTER => &FREEBOOTER_TRIGGERS,
        SMAUG => &SMAUG_TRIGGERS,
        BIOTECH => &BIOTECH_TRIGGERS,
        SACKVILLE => &SACKVILLE_TRIGGERS,
        PURSUIT => &PURSUIT_TRIGGERS,
        _ => &[],
    }
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    if name == SMAUG && *effect == smaug_attacks() {
        return Some(TargetSpec::AnyTarget);
    }
    if (name == BIOTECH && *effect == biotech_artifact_sacrificed())
        || (name == SACKVILLE && *effect == sackville_token_sacrificed())
    {
        return Some(TargetSpec::TargetOpponent);
    }
    if name == PURSUIT && *effect == pursuit_attack() {
        return Some(TargetSpec::AttackingCreature);
    }
    triggers_for(name)
        .iter()
        .any(|def| (def.effect)() == *effect)
        .then_some(TargetSpec::None)
}

/// Trigger conditions owned by this lane, carried as
/// `EternalTriggerV1::PopularW14V1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerV1 {
    /// Biotech Specialist: "Whenever you sacrifice an artifact".
    YouSacrificeArtifact,
    /// The Sackville-Bagginses: "Whenever you sacrifice a token".
    YouSacrificeToken,
}

const fn condition(kind: TriggerV1) -> TriggerCondition {
    TriggerCondition::StandardV1(StandardTriggerV1::EternalV1(
        EternalTriggerV1::PopularW14V1(kind),
    ))
}

/// Matches a `Sacrificed` marker against the sacrificed permanent's
/// recorded last-known types and token-ness. These conditions check their
/// own source: a sacrifice trigger looks back in time (603.10a), so a source
/// that saw the sacrifice triggers even if it left the battlefield later in
/// the same event batch, or together with the sacrificed permanent.
pub(crate) fn trigger_matches(
    condition: TriggerV1,
    events: &[CommittedEvent],
    index: usize,
    source: ObjectId,
    state: &GameState,
) -> bool {
    let Some(record) = sacrifice_record(state, events, index) else {
        return false;
    };
    let wanted = match condition {
        TriggerV1::YouSacrificeArtifact => record.artifact,
        TriggerV1::YouSacrificeToken => record.token,
    };
    wanted && saw_sacrifice(state, events, index, source, record.controller)
}

/// Whether `source` was on the battlefield under `player`'s control, with
/// its printed abilities, when the sacrifice at `events[index]` happened.
fn saw_sacrifice(
    state: &GameState,
    events: &[CommittedEvent],
    index: usize,
    source: ObjectId,
    player: PlayerId,
) -> bool {
    let Some(live) = state.objects.try_get(source) else {
        return false;
    };
    let entered = |event: &CommittedEvent| matches!(event, CommittedEvent::ZoneChange { object, to: Zone::Battlefield, .. } if *object == source);
    let after = &events[index + 1..];
    let departure = after.iter().position(|event| {
        matches!(event, CommittedEvent::ZoneChange { object, from: Zone::Battlefield, .. } if *object == source)
    });
    match departure {
        // It left after the sacrifice, under the sacrificer's control and
        // with its abilities, and had not just arrived.
        Some(at) => {
            let CommittedEvent::ZoneChange {
                controller_before, ..
            } = &after[at]
            else {
                return false;
            };
            let abilities_removed = at
                .checked_sub(1)
                .and_then(|previous| after.get(previous))
                .is_some_and(|event| {
                    matches!(event, CommittedEvent::PrintedAbilitiesRemovedBeforeZoneChange { object, .. } if *object == source)
                });
            *controller_before == player && !abilities_removed && !after[..at].iter().any(entered)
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

// ---- Choices ------------------------------------------------------------------

/// E3 resolution choices owned by this lane.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChoiceV1 {
    /// Witherbloom Charm: up to one permanent its controller controls, to
    /// sacrifice.
    WitherbloomSacrifice,
    /// The Sackville-Bagginses: up to one other creature or artifact its
    /// controller controls, to sacrifice.
    SackvilleSacrifice,
    /// Lively Dirge: up to one creature card with mana value 4 or less in
    /// its controller's graveyard, the first card to return.
    DirgeFirst,
    /// Lively Dirge: up to one more creature card, other than `first`, whose
    /// mana value fits in what `first` left of the total of 4.
    DirgeSecond { first: EffectObjectBinding },
}

impl ChoiceV1 {
    pub(crate) fn chooser_private(&self) -> bool {
        match self {
            // Battlefields and graveyards are public.
            Self::WitherbloomSacrifice
            | Self::SackvilleSacrifice
            | Self::DirgeFirst
            | Self::DirgeSecond { .. } => false,
        }
    }

    pub(crate) fn public_purpose(&self) -> crate::rl::TargetSelectionPurposeV4 {
        match self {
            Self::WitherbloomSacrifice | Self::SackvilleSacrifice => {
                crate::rl::TargetSelectionPurposeV4::PermanentSelection
            }
            Self::DirgeFirst | Self::DirgeSecond { .. } => {
                crate::rl::TargetSelectionPurposeV4::CardSelection
            }
        }
    }

    /// Object incarnations this choice refers to beyond its candidates.
    pub(crate) fn referenced_bindings(&self) -> Vec<EffectObjectBinding> {
        match self {
            Self::DirgeSecond { first } => vec![*first],
            Self::WitherbloomSacrifice | Self::SackvilleSacrifice | Self::DirgeFirst => Vec::new(),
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
            if !still_offered(state, choice, selected, player) {
                return Err("Witherbloom Charm can only sacrifice a permanent you control".into());
            }
            if sacrifice(state, selected) {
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
        ChoiceV1::SackvilleSacrifice => {
            let player = continuation.ctx.controller;
            if choice.player != player || bindings.len() > 1 {
                return Err("The Sackville-Bagginses' sacrifice choice changed".into());
            }
            let Some(selected) = bindings.first().copied() else {
                // Declined: nothing is drawn or created.
                return Ok(false);
            };
            if !still_offered(state, choice, selected, player)
                || selected.object == continuation.ctx.source
                || !creature_or_artifact(state, selected.object)
            {
                return Err(
                    "The Sackville-Bagginses can only sacrifice another creature or artifact you control"
                        .into(),
                );
            }
            if sacrifice(state, selected) {
                // "If you do, draw a card and create a Treasure token."
                continuation.frames.push(EffectFrame::Program {
                    op: EffectOp::Sequence(vec![
                        EffectOp::DrawCards {
                            player: PlayerRef::Controller,
                            count: 1,
                        },
                        create_treasure(),
                    ]),
                    path: choice.path.clone(),
                });
            }
            Ok(false)
        }
        ChoiceV1::DirgeFirst => {
            let player = continuation.ctx.controller;
            if choice.player != player || bindings.len() > 1 {
                return Err("Lively Dirge's return choice changed".into());
            }
            let Some(first) = bindings.first().copied() else {
                // Declined: nothing returns.
                return Ok(false);
            };
            let Some(spent) = dirge_card_value(state, player, first, DIRGE_TOTAL_MANA_VALUE) else {
                return Err(
                    "Lively Dirge returns only creature cards with mana value 4 or less from your graveyard"
                        .into(),
                );
            };
            let second = dirge_candidates(
                state,
                player,
                Some(first.object),
                DIRGE_TOTAL_MANA_VALUE - spent,
            );
            if offer_up_to_one(
                continuation,
                ChoiceV1::DirgeSecond { first },
                second,
                choice.path.clone(),
            ) {
                return Ok(true);
            }
            // No other card fits what is left of the total.
            dirge_return_cards(state, player, &[first]);
            Ok(false)
        }
        ChoiceV1::DirgeSecond { first } => {
            let player = continuation.ctx.controller;
            if choice.player != player || bindings.len() > 1 {
                return Err("Lively Dirge's return choice changed".into());
            }
            let Some(spent) = dirge_card_value(state, player, *first, DIRGE_TOTAL_MANA_VALUE)
            else {
                return Err("Lively Dirge's first card left the graveyard".into());
            };
            let Some(second) = bindings.first().copied() else {
                // Only the first card returns.
                dirge_return_cards(state, player, &[*first]);
                return Ok(false);
            };
            if second.object == first.object
                || dirge_card_value(state, player, second, DIRGE_TOTAL_MANA_VALUE - spent).is_none()
            {
                return Err(
                    "Lively Dirge's two creature cards must total mana value 4 or less".into(),
                );
            }
            // Both enter at once.
            dirge_return_cards(state, player, &[*first, second]);
            Ok(false)
        }
    }
}
