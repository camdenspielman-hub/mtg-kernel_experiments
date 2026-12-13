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
//! even after an evoked Deceit has been sacrificed. A creature that enters
//! as a copy of Deceit (Superior Spider-Man's Mind Swap from a graveyard,
//! Phantasmal Image, Phyrexian Metamorph, Mockingbird) has both triggers,
//! and they read the mana spent to cast that creature, so C7c records it for
//! those spells too (`may_enter_as_copy`). The copy was not evoked, so it is
//! not sacrificed.
//!
//! Which colors a cast spends is the payer's choice (601.2h). The automatic
//! payment taps for each pip the first source in battlefield order that can
//! pay it, and pays generic mana with each source's first color, so from
//! the deck's U/B dual lands it often spent one black (or {U}{B} on an
//! evoke). With no mana floating, the payment for Deceit, and for Superior
//! Spider-Man while a Deceit card is in a graveyard, first tries a payment
//! that spends {U}{U}{B}{B}, then {U}{U}, then {B}{B}
//! (`deceit_color_payments`, used by `spell_costs_v1`), and otherwise pays
//! as before. A player who floats mana first chooses the colors themselves.
//!
//! Uldaros Theorix's entry trigger is The One Ring's "if you cast it"
//! condition (`EternalTriggerV1::EntersAfterCastV1`: it entered from the
//! stack as a cast permanent spell, not a spell copy). Its targets are
//! `TargetV1::NonlandCardOfEachCardTypeInYourGraveyard`: distinct nonland
//! cards in its controller's graveyard that can each be assigned a different
//! card type they have (a bipartite matching), which is what "up to one
//! target nonland card of each card type" allows with one word "target"
//! (601.2c). As it resolves (`OpV1::UldarosEntersV1`) it exiles the targets
//! still legal in one batch and creates a copy of each card it exiled, in
//! exile, owned and controlled by its controller (707.12). The copies are
//! listed in `StateV1::card_copies`. Its controller may then cast copies one
//! at a time without paying their mana costs, through the resolution-cast
//! path (`resolution_cast_v1`, 608.2g): each offer (`ChoiceV1::UldarosCastV1`)
//! lists the copies castable with the mana value left of the total of 6, and
//! the cast is limited to that mana value. The next offer is the program
//! frame `OpV1::UldarosCastV1`, staged under the offer, which charges the
//! mana value of each copy cast since (as the spell it became) and offers
//! again. Declining, or having nothing castable left, ends the loop, and the
//! copies not cast cease to exist (704.5e). A permanent copy becomes a token
//! as it resolves (`event.rs`, 608.3f), and a copy anywhere but the stack and
//! the battlefield ceases to exist as a state-based action (`trigger.rs`).
//! A copy's additional costs are still paid (118.9d): a copy of Bitter
//! Triumph chooses between its discard and paying 3 life as its cast mode
//! (`eternal_legacy_e8a_v1::graveyard_life_choice`, extended to exile).

use crate::card_def::{CardDef, CardType, DynamicValueDef, TargetSpec, CARD_DEFS};
use crate::effect::{
    EffectCond, EffectContinuation, EffectFrame, EffectObjectBinding, EffectOp, ExecCtx, ObjectRef,
    PlayerRef, TargetRef,
};
use crate::eternal_cards_v1::e3::{self, E3ChoiceKindV1, E3ChoiceV1};
use crate::eternal_cards_v1::{EternalOpV1, EternalTriggerV1};
use crate::eternal_cube_c7c_v1::C7cTriggerV1;
use crate::eternal_vintage_e7b_v1::E7bTriggerV1;
use crate::event::{self, ProposedEvent};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{ManaColor, Pip};
use crate::standard_cards_v1::{StandardOpV1, StandardTargetV1, StandardTriggerV1};
use crate::state::{GameObject, GameState, ObjectStateV4, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

pub const DECEIT: &str = "Deceit";
pub const THEORIX_CHARM: &str = "Theorix Charm";
pub const WINTERNIGHT_STORIES: &str = "Winternight Stories";
pub const ULDAROS_THEORIX: &str = "Uldaros Theorix";
/// Uldaros Theorix: "spells with total mana value 6 or less".
const ULDAROS_TOTAL_MANA_VALUE: u16 = 6;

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
    /// Uldaros Theorix's entry: "exile up to one target nonland card of each
    /// card type from your graveyard. Copy those cards." Then the first offer
    /// to cast copies.
    UldarosEntersV1,
    /// The next offer to cast one of Uldaros Theorix's `copies` (those not
    /// cast when this step was staged), `spent` being the total mana value
    /// of the copies cast before then. Staged under each offer; never part
    /// of a printed program.
    UldarosCastV1 {
        copies: Vec<EffectObjectBinding>,
        spent: u16,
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
            Self::DiscardUnlessV1 { .. } | Self::UldarosEntersV1 | Self::UldarosCastV1 { .. } => {
                true
            }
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
        OpV1::UldarosEntersV1 => uldaros_enters(state, continuation, path),
        OpV1::UldarosCastV1 { copies, spent } => {
            uldaros_next_cast(state, continuation, copies.clone(), *spent, path)
        }
    }
}

pub(crate) fn execute(leaf: &OpV1, ctx: &ExecCtx, state: &mut GameState) {
    match leaf {
        // The choice runs in `drive`.
        OpV1::DiscardUnlessV1 { .. } | OpV1::UldarosEntersV1 | OpV1::UldarosCastV1 { .. } => {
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
        ULDAROS_THEORIX => &ULDAROS_TRIGGERS,
        _ => &[],
    }
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    match name {
        DECEIT if *effect == deceit_bounce() => Some(DECEIT_BOUNCE_TARGET),
        DECEIT if *effect == deceit_discard() => Some(TargetSpec::TargetOpponent),
        DECEIT if *effect == evoke_sacrifice() => Some(TargetSpec::None),
        ULDAROS_THEORIX if *effect == uldaros_enters_effect() => {
            Some(TargetV1::NonlandCardOfEachCardTypeInYourGraveyard.spec())
        }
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

/// Whether the automatic payment for a spell named `name` tries Deceit's
/// colors first (`deceit_color_payments`): Deceit itself, and Superior
/// Spider-Man while a Deceit card is in a graveyard, since it may enter as a
/// copy of that card. Only with no mana floating: floating mana is how a
/// player chooses the colors themselves, and the ordinary payment spends it
/// first.
pub(crate) fn prefers_deceit_colors(name: &str, player: PlayerId, state: &GameState) -> bool {
    let may_spend = name == DECEIT
        || name == crate::eternal_cube_c8b_v1::SUPERIOR_SPIDER_MAN
            && state.players.iter().any(|seat| {
                seat.graveyard.iter().any(|&card| {
                    CARD_DEFS[usize::from(state.objects.get(card).card_def)].name == DECEIT
                })
            });
    let seat = &state.players[player.index()];
    may_spend
        && seat.mana_pool.iter().all(|&amount| amount == 0)
        && seat.restricted_mana_pool.0.is_empty()
}

/// The costs to try paying first, in order, for a spell that prefers
/// Deceit's colors: `pips` and `generic` rewritten so that any payment of
/// them spends {U}{U}{B}{B} (both of Deceit's triggers), then {U}{U}, then
/// {B}{B}. Hybrid {U/B} pips become blue or black first, then generic mana
/// becomes blue or black pips, so a payment of a rewritten cost also pays
/// the printed one (generic mana may be paid with mana of any type). A cost
/// that cannot spend the colors, or already must, is left out. The solver
/// pays each pip with the first source in battlefield order that can, and
/// generic mana with each source's first color, so from U/B dual lands the
/// printed cost alone often spends one black (or {U}{B} on an evoke).
pub(crate) fn deceit_color_payments(pips: &[Pip], generic: u32) -> Vec<(Vec<Pip>, u32)> {
    [(2, 2), (2, 0), (0, 2)]
        .into_iter()
        .filter_map(|(blue, black)| spending_at_least(pips, generic, blue, black))
        .collect()
}

/// `pips` and `generic` rewritten to spend at least `blue` {U} and `black`
/// {B}, or `None` when the cost cannot, or needs no rewrite to.
fn spending_at_least(
    pips: &[Pip],
    generic: u32,
    blue: usize,
    black: usize,
) -> Option<(Vec<Pip>, u32)> {
    let mut pips = pips.to_vec();
    let mut needed = [(ManaColor::U, blue), (ManaColor::B, black)];
    for (color, count) in &mut needed {
        let printed = pips
            .iter()
            .filter(|&&pip| pip == Pip::Colored(*color))
            .count();
        *count = count.saturating_sub(printed);
    }
    let mut rewritten = false;
    for pip in &mut pips {
        let Pip::Hybrid(first, second) = *pip else {
            continue;
        };
        if let Some((color, count)) = needed
            .iter_mut()
            .find(|(color, count)| *count > 0 && (first == *color || second == *color))
        {
            *pip = Pip::Colored(*color);
            *count -= 1;
            rewritten = true;
        }
    }
    let from_generic = needed.iter().map(|&(_, count)| count).sum::<usize>();
    let generic = generic.checked_sub(u32::try_from(from_generic).ok()?)?;
    if !rewritten && from_generic == 0 {
        return None;
    }
    for (color, count) in needed {
        pips.extend(std::iter::repeat_n(Pip::Colored(color), count));
    }
    Some((pips, generic))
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

// ---- Uldaros Theorix -------------------------------------------------------------

/// "When Uldaros Theorix enters, if you cast him": it entered from the stack
/// as a cast permanent spell (The One Ring's condition). The condition
/// cannot change before the trigger resolves.
const ENTERS_AFTER_CAST: TriggerCondition = TriggerCondition::StandardV1(
    StandardTriggerV1::EternalV1(EternalTriggerV1::EntersAfterCastV1),
);

const ULDAROS_TRIGGERS: [TriggeredAbilityDef; 1] =
    [trigger(ENTERS_AFTER_CAST, uldaros_enters_effect)];

/// Uldaros Theorix's entry trigger, targeting
/// `TargetV1::NonlandCardOfEachCardTypeInYourGraveyard`.
pub fn uldaros_enters_effect() -> EffectOp {
    op(OpV1::UldarosEntersV1)
}

/// The card types a nonland card can have (205.2a without land). Battle has
/// no `CardType` in this engine.
const NONLAND_CARD_TYPES: [CardType; 7] = [
    CardType::Artifact,
    CardType::Creature,
    CardType::Enchantment,
    CardType::Instant,
    CardType::Kindred,
    CardType::Planeswalker,
    CardType::Sorcery,
];

/// Target filters owned by this lane, carried as
/// `StandardTargetV1::PopularW16V1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetV1 {
    /// Uldaros Theorix: "up to one target nonland card of each card type
    /// from your graveyard". One word "target", so the cards are distinct
    /// (601.2c), and each must fill a different card type it has.
    NonlandCardOfEachCardTypeInYourGraveyard,
}

impl TargetV1 {
    pub(crate) const fn spec(self) -> TargetSpec {
        TargetSpec::StandardV1(StandardTargetV1::PopularW16V1(self))
    }

    /// How many targets this filter takes, and how many at least.
    pub(crate) fn counts(self) -> (u8, u8) {
        match self {
            Self::NonlandCardOfEachCardTypeInYourGraveyard => (NONLAND_CARD_TYPES.len() as u8, 0),
        }
    }

    pub(crate) fn zone(self) -> Zone {
        match self {
            Self::NonlandCardOfEachCardTypeInYourGraveyard => Zone::Graveyard,
        }
    }

    /// Whether `object` may be one of the targets on its own: a nonland card
    /// in `controller`'s graveyard.
    pub(crate) fn matches(self, controller: PlayerId, object: ObjectId, state: &GameState) -> bool {
        match self {
            Self::NonlandCardOfEachCardTypeInYourGraveyard => {
                card_type_mask(controller, object, state) != 0
            }
        }
    }

    /// The legal next targets after `prefix`: matching cards not chosen yet
    /// that, with the chosen cards still matching, can each have a different
    /// card type.
    pub(crate) fn legal(
        self,
        controller: PlayerId,
        prefix: &[Target],
        state: &GameState,
    ) -> Vec<Target> {
        if prefix.len() >= usize::from(self.counts().0) {
            return Vec::new();
        }
        let mut masks: Vec<u8> = Vec::with_capacity(prefix.len() + 1);
        for (index, target) in prefix.iter().enumerate() {
            let Target::Object(object) = *target else {
                continue;
            };
            if prefix[..index].contains(target) {
                continue;
            }
            let mask = card_type_mask(controller, object, state);
            if mask != 0 {
                masks.push(mask);
            }
        }
        state.players[controller.index()]
            .graveyard
            .iter()
            .copied()
            .filter(|&card| !prefix.contains(&Target::Object(card)))
            .filter(|&card| {
                let mask = card_type_mask(controller, card, state);
                mask != 0 && {
                    masks.push(mask);
                    let fits = types_assignable(&masks);
                    masks.pop();
                    fits
                }
            })
            .map(Target::Object)
            .collect()
    }
}

/// The nonland card types `object` has, one bit per `NONLAND_CARD_TYPES`
/// entry, if it is a nonland card in `controller`'s graveyard; 0 otherwise.
fn card_type_mask(controller: PlayerId, object: ObjectId, state: &GameState) -> u8 {
    let Some(live) = state.objects.try_get(object) else {
        return 0;
    };
    if live.zone != Zone::Graveyard
        || live.owner != controller
        || live.v4.is_token
        || live.spell_copy_origin.is_some()
        || is_card_copy(state, object)
        || !state.players[controller.index()]
            .graveyard
            .contains(&object)
        || crate::engine::object_has_type(state, object, CardType::Land)
    {
        return 0;
    }
    NONLAND_CARD_TYPES
        .iter()
        .enumerate()
        .filter(|&(_, &card_type)| crate::engine::object_has_type(state, object, card_type))
        .fold(0, |mask, (bit, _)| mask | 1 << bit)
}

/// Whether each card (by its card type mask) can be given a different card
/// type it has: a bipartite matching, by augmenting paths.
fn types_assignable(masks: &[u8]) -> bool {
    fn augment(
        card: usize,
        masks: &[u8],
        holder: &mut [Option<usize>; NONLAND_CARD_TYPES.len()],
        seen: &mut u8,
    ) -> bool {
        for bit in 0..NONLAND_CARD_TYPES.len() {
            let flag = 1u8 << bit;
            if masks[card] & flag == 0 || *seen & flag != 0 {
                continue;
            }
            *seen |= flag;
            let current = holder[bit];
            if current.is_none_or(|other| augment(other, masks, holder, seen)) {
                holder[bit] = Some(card);
                return true;
            }
        }
        false
    }
    if masks.len() > NONLAND_CARD_TYPES.len() {
        return false;
    }
    let mut holder = [None; NONLAND_CARD_TYPES.len()];
    (0..masks.len()).all(|card| augment(card, masks, &mut holder, &mut 0))
}

/// The copy `binding` is still uncast in exile.
fn copy_in_exile(state: &GameState, binding: EffectObjectBinding) -> bool {
    binding.expected_zone == Zone::Exile
        && state.exile.contains(&binding.object)
        && state.objects.try_get(binding.object).is_some_and(|live| {
            live.zone == Zone::Exile && live.zone_change_count == binding.expected_zone_change_count
        })
}

/// Uldaros Theorix's entry, as it resolves: exiles the targets still legal
/// in one batch, copies each card it exiled, and offers the first cast.
fn uldaros_enters(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    path: Vec<u16>,
) -> Result<bool, String> {
    let controller = continuation.ctx.controller;
    let source = continuation.ctx.source;
    let filter = TargetV1::NonlandCardOfEachCardTypeInYourGraveyard;
    let mut moving: Vec<(ObjectId, u32)> = Vec::new();
    for (index, target) in continuation.ctx.targets.iter().enumerate() {
        let Target::Object(card) = *target else {
            continue;
        };
        if !continuation.ctx.target_incarnation_matches(index, state)
            || !filter.matches(controller, card, state)
            || moving.iter().any(|&(seen, _)| seen == card)
        {
            continue;
        }
        moving.push((card, state.objects.get(card).zone_change_count));
    }
    if !moving.is_empty() {
        let events = moving
            .iter()
            .map(|&(card, _)| ProposedEvent::zone_change(card, Zone::Exile))
            .collect();
        if let Err(crossed) = event::try_propose_and_commit_batch(state, events) {
            crossed.settle_at(state, source);
            return Err(crate::step_bound_v1::RECONSTRUCTION_CROSSED_V1.to_string());
        }
    }
    // "Copy those cards": each card this exile put into exile.
    let mut copies = Vec::with_capacity(moving.len());
    for (card, before) in moving {
        let live = state.objects.get(card);
        if live.zone == Zone::Exile
            && before.checked_add(1) == Some(live.zone_change_count)
            && state.exile.contains(&card)
        {
            copies.push(create_copy(state, card, controller));
        }
    }
    offer_uldaros_cast(state, continuation, copies, 0, path)
}

/// Creates a copy of the exiled `card` in exile (707.12), owned and
/// controlled by `controller`, with the card's copiable values.
fn create_copy(state: &mut GameState, card: ObjectId, controller: PlayerId) -> EffectObjectBinding {
    let card_def = state.objects.get(card).card_def;
    let copy = state.objects.push(GameObject {
        card_def,
        name: CARD_DEFS[usize::from(card_def)].object_name.into(),
        owner: controller,
        controller,
        zone: Zone::Exile,
        tapped: false,
        summoning_sick: false,
        damage: 0,
        counters: Default::default(),
        attachments: Vec::new(),
        v4: ObjectStateV4::from_card_def(card_def),
        spell_copy_origin: None,
        plotted_turn: None,
        zone_change_count: 0,
    });
    state.exile.push(copy);
    state_mut(state).card_copies.push(copy);
    EffectObjectBinding {
        object: copy,
        expected_zone: Zone::Exile,
        expected_zone_change_count: 0,
    }
}

/// The step after a cast: charges the mana value of each copy cast since the
/// last offer (the spell it is now, so with the X it was cast for) and
/// offers again.
fn uldaros_next_cast(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    copies: Vec<EffectObjectBinding>,
    spent: u16,
    path: Vec<u16>,
) -> Result<bool, String> {
    let mut spent = spent;
    let mut left = Vec::with_capacity(copies.len());
    for copy in copies {
        if copy_in_exile(state, copy) {
            left.push(copy);
        } else {
            spent = spent.saturating_add(crate::engine::object_mana_value(state, copy.object));
        }
    }
    offer_uldaros_cast(state, continuation, left, spent, path)
}

/// Offers up to one of the uncast `copies` that can be cast without paying
/// its mana cost with mana value at most what is left of the total, staging
/// the next offer under it. With none castable, the copies not cast cease
/// to exist.
fn offer_uldaros_cast(
    state: &mut GameState,
    continuation: &mut EffectContinuation,
    copies: Vec<EffectObjectBinding>,
    spent: u16,
    path: Vec<u16>,
) -> Result<bool, String> {
    let controller = continuation.ctx.controller;
    let budget = ULDAROS_TOTAL_MANA_VALUE.saturating_sub(spent);
    let castable: Vec<EffectObjectBinding> = copies
        .iter()
        .copied()
        .filter(|&copy| {
            copy_in_exile(state, copy)
                && crate::engine::resolution_cast_v1::can_cast_exiled_without_mana(
                    state,
                    controller,
                    copy,
                    Some(budget),
                )
        })
        .collect();
    if castable.is_empty() || spent > ULDAROS_TOTAL_MANA_VALUE {
        cease_copies(state, &copies, continuation.ctx.source)?;
        return Ok(false);
    }
    continuation.frames.push(EffectFrame::Program {
        op: op(OpV1::UldarosCastV1 { copies, spent }),
        path: path.clone(),
    });
    let choice = E3ChoiceV1 {
        kind: E3ChoiceKindV1::PopularW16V1(ChoiceV1::UldarosCastV1 { budget }),
        player: controller,
        candidates: castable
            .iter()
            .map(|binding| Target::Object(binding.object))
            .collect(),
        bindings: castable,
        min: 0,
        max: 1,
        ordered: false,
        path,
        remaining: continuation.frames.clone(),
    };
    e3::offer(continuation, choice);
    Ok(true)
}

/// The copies in `copies` still uncast in exile cease to exist (704.5e).
fn cease_copies(
    state: &mut GameState,
    copies: &[EffectObjectBinding],
    source: ObjectId,
) -> Result<(), String> {
    for &copy in copies {
        if !copy_in_exile(state, copy) {
            continue;
        }
        if let Err(crossed) = event::try_cease_to_exist(state, copy.object) {
            crossed.settle_at(state, source);
            return Err(crate::step_bound_v1::RECONSTRUCTION_CROSSED_V1.to_string());
        }
    }
    Ok(())
}

/// The copy an affirmative answer to `ChoiceV1::UldarosCastV1` casts; the
/// cast itself is staged by `resolution_cast_v1::stage`.
pub(crate) fn resolution_cast_card(
    choice: &E3ChoiceV1,
    selected: &[Target],
) -> Option<EffectObjectBinding> {
    if !matches!(
        choice.kind,
        E3ChoiceKindV1::PopularW16V1(ChoiceV1::UldarosCastV1 { .. })
    ) {
        return None;
    }
    let &Target::Object(object) = selected.first()? else {
        return None;
    };
    choice
        .bindings
        .iter()
        .copied()
        .find(|binding| binding.object == object)
}

/// The largest mana value the copy an answer to `choice` casts may have.
pub(crate) fn resolution_cast_limit(choice: &E3ChoiceV1) -> Option<u16> {
    match choice.kind {
        E3ChoiceKindV1::PopularW16V1(ChoiceV1::UldarosCastV1 { budget }) => Some(budget),
        _ => None,
    }
}

/// Authenticates the cast an answer to `ChoiceV1::UldarosCastV1` authorized.
pub(crate) fn validate_resolution_cast(
    suspended: &EffectContinuation,
    choice: &E3ChoiceV1,
    selected: &[Target],
    permission: crate::engine::resolution_cast_v1::ResolutionPermissionV1,
) -> Result<(), String> {
    if resolution_cast_card(choice, selected) != Some(permission.card)
        || selected.len() != 1
        || permission.card.expected_zone != Zone::Exile
        || permission.card.expected_zone_change_count != 0
        || permission.land
        || permission.maximum_mana_value.is_none()
        || permission.maximum_mana_value != resolution_cast_limit(choice)
        || permission.controller != choice.player
        || suspended.ctx.controller != choice.player
        || suspended.frames != choice.remaining
    {
        return Err("Uldaros Theorix's cast answer does not authorize this cast".into());
    }
    Ok(())
}

/// Whether `object` is a copy of a card Uldaros Theorix created. Such a copy
/// is not a card.
pub(crate) fn is_card_copy(state: &GameState, object: ObjectId) -> bool {
    read_state(state).is_some_and(|w16| w16.card_copies.contains(&object))
}

/// Whether the copy `object` is listed in a zone other than the stack and
/// the battlefield, where it ceases to exist (704.5e). The copies an Uldaros
/// trigger is still offering wait for it: the resolution is in progress, or
/// paused while a copy is cast.
fn card_copy_ceases(state: &GameState, object: ObjectId) -> bool {
    let Some(live) = state.objects.try_get(object) else {
        return false;
    };
    let seat = &state.players[live.owner.index()];
    let listed = match live.zone {
        Zone::Exile => state.exile.contains(&object),
        Zone::Graveyard => seat.graveyard.contains(&object),
        Zone::Hand => seat.hand.contains(&object),
        Zone::Library => seat.library.contains(&object),
        _ => false,
    };
    listed
        && !(live.zone == Zone::Exile
            && live.zone_change_count == 0
            && (state.engine.pending_effect.is_some()
                || crate::engine::resolution_cast_v1::paused_parent(state).is_some()))
}

/// Adds the copies that cease to exist to the state-based action's tokens
/// that cease to exist (`trigger::sba_fixed_point`).
pub(crate) fn with_ceasing_card_copies(
    state: &GameState,
    mut leaving: Vec<ObjectId>,
) -> Vec<ObjectId> {
    let Some(w16) = read_state(state) else {
        return leaving;
    };
    for &copy in &w16.card_copies {
        if !leaving.contains(&copy) && card_copy_ceases(state, copy) {
            leaving.push(copy);
        }
    }
    leaving
}

// ---- State -----------------------------------------------------------------------

/// Per-game state of this lane.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StateV1 {
    /// Every copy of a card Uldaros Theorix has created. Arena ids are never
    /// reused.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    card_copies: Vec<ObjectId>,
}

impl StateV1 {
    pub(crate) fn is_empty(&self) -> bool {
        self.card_copies.is_empty()
    }
}

fn read_state(state: &GameState) -> Option<&StateV1> {
    state
        .eternal_v1
        .as_ref()
        .map(|eternal| &eternal.popular_w16)
}

fn state_mut(state: &mut GameState) -> &mut StateV1 {
    &mut state
        .eternal_v1
        .get_or_insert_with(Default::default)
        .popular_w16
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
    /// Uldaros Theorix: up to one of its copies to cast without paying its
    /// mana cost, with mana value at most `budget` (what is left of the total
    /// of 6). Choosing one is intercepted by `resolution_cast_card` and cast
    /// with that limit; declining reaches `finish_selection`.
    UldarosCastV1 { budget: u16 },
}

impl ChoiceV1 {
    pub(crate) fn chooser_private(&self) -> bool {
        match self {
            // The hand is hidden.
            Self::DiscardUnlessV1 { .. } => true,
            // The copies are in exile, face up.
            Self::UldarosCastV1 { .. } => false,
        }
    }

    pub(crate) fn public_purpose(&self) -> crate::rl::TargetSelectionPurposeV4 {
        match self {
            Self::DiscardUnlessV1 { .. } | Self::UldarosCastV1 { .. } => {
                crate::rl::TargetSelectionPurposeV4::CardSelection
            }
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
        ChoiceV1::UldarosCastV1 { .. } => {
            // A chosen copy is cast through `resolution_cast_card`; only
            // declining arrives here. It ends the casting, and the copies
            // not cast cease to exist.
            if !bindings.is_empty() || choice.player != continuation.ctx.controller {
                return Err("Uldaros Theorix's cast answer changed".into());
            }
            let Some(EffectFrame::Program {
                op:
                    EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::PopularW16V1(
                        OpV1::UldarosCastV1 { copies, .. },
                    ))),
                ..
            }) = continuation.frames.pop()
            else {
                return Err("Uldaros Theorix's next cast offer is missing".into());
            };
            cease_copies(state, &copies, continuation.ctx.source)?;
            Ok(false)
        }
    }
}
