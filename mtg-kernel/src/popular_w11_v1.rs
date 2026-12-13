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
//! - Ba Sing Se: enters tapped unless its controller controls a basic land
//!   (`EntersTappedUnlessControllerDef::ControlsBasicLandV1`), taps for {G},
//!   and "{2}{G}, {T}: Earthbend 2. Activate only as a sorcery." Earthbend
//!   is wave C9a's Badgermole Cub machinery with a count
//!   (`eternal_cube_c9a_v1::earthbend`): target land you control becomes a
//!   0/0 creature with haste that's still a land, gets two +1/+1 counters,
//!   and returns to the battlefield tapped when it dies or is exiled.
//! - Earthbender Ascension: its enter trigger earthbends 2 (targeting a land
//!   you control), then searches for a basic land card to put onto the
//!   battlefield tapped, then shuffles. Its landfall trigger puts a quest
//!   counter on the exact enchantment incarnation; when it does, if that
//!   incarnation has four or more quest counters, a reflexive trigger puts a
//!   +1/+1 counter on target creature you control and gives it trample until
//!   end of turn. The reflexive trigger rechecks the count as it resolves,
//!   using the enchantment's last known counters if it has left (the named
//!   counter rows of an old incarnation are retained).
//! - Elven Passage: "{T}, Pay 1 life, Sacrifice this land" searches for a
//!   basic land card, puts it onto the battlefield tapped, then shuffles.
//!   Then its controller may behold an Elf (choose an Elf they control or
//!   reveal an Elf card from their hand); if they do, that land untaps. "That
//!   land" is the library card the search moved onto the battlefield.
//! - Sapling Nursery: affinity for Forests (`generic_cost_reduction_for`
//!   counts the Forests its caster controls). Landfall creates a 3/4 green
//!   Treefolk token with reach. "{1}{G}, Exile this enchantment" gives the
//!   Treefolk and Forests its controller controls as the ability resolves
//!   indestructible until end of turn (611.2c: later arrivals don't gain it).
//! - Lumbering Worldwagon: its power is the number of lands its controller
//!   controls (a characteristic-defining ability, read through
//!   `standard_statics_v1::characteristic_defining_power`). Whenever it
//!   enters or attacks, its controller may search for a basic land card,
//!   put it onto the battlefield tapped, then shuffle; declining neither
//!   searches nor shuffles. Crew 4 is the shared Vehicle animation.
//! - Meltstrider's Resolve: "Enchant creature you control" (cast at a
//!   creature its caster controls; once another player controls the host,
//!   the Aura is put into its owner's graveyard, 704.5m). It gives +0/+2.
//!   Its enter trigger makes the enchanted creature fight up to one target
//!   creature an opponent controls; "enchanted creature" is the Aura's host
//!   as the trigger resolves, or the host it last had if the Aura has left
//!   the battlefield (608.2h). If either creature is gone, or the target is
//!   illegal, no damage is dealt (the fight rule). The enchanted creature
//!   can't be blocked by more than one creature (`maximum_blockers`, read by
//!   the blocker legality and the block enumerators).
//! - Esper Origins: surveil 2, then gain 2 life. If the spell was cast from a
//!   graveyard (flashback {3}{G}, or any other graveyard cast), it exiles
//!   itself, then returns to the battlefield transformed under its owner's
//!   control with a finality counter on it; it has then already left the
//!   stack, so its resolution moves it nowhere else
//!   (`left_stack_while_resolving`). Its back face, Summon: Esper Maduin, is
//!   a 4/4 Saga creature whose chapters live on the back face only
//!   (`CardDef::saga_for_face`): I reveals the top card of its controller's
//!   library and puts it into their hand if it is a permanent card, II adds
//!   {G}{G}, III gives the other creatures its controller controls +2/+2 and
//!   trample until end of turn. After III it is sacrificed, and the finality
//!   counter exiles it instead.

use crate::card_def::{CardType, Keywords, Subtype, TargetSpec, CARD_DEFS};
use crate::effect::{
    EffectContinuation, EffectFrame, EffectObjectBinding, EffectOp, ExecCtx, LibraryCardFilter,
    LibrarySearchDestinationV1, ObjectRef, PlayerRef,
};
use crate::eternal_cards_v1::e3::E3ChoiceV1;
use crate::eternal_cards_v1::EternalOpV1;
use crate::eternal_cube_c9a_v1::C9aOpV1;
use crate::eternal_legacy_e7a_v1::E7aOpV1;
use crate::event::{self, ProposedEvent};
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaColor;
use crate::popular_counters_v1::{self as counters, CounterV1};
use crate::standard_cards_v1::{StandardOpV1, StandardTargetV1};
use crate::state::{GameState, ObjectLinkV4, StackItem, StackItemKind, Target, Zone};
use crate::trigger::{TriggerCondition, TriggeredAbilityDef};
use serde::{Deserialize, Serialize};

const SAZHS_CHOCOBO: &str = "Sazh's Chocobo";
const MIGHTFORM_HARMONIZER: &str = "Mightform Harmonizer";
const BA_SING_SE: &str = "Ba Sing Se";
const EARTHBENDER_ASCENSION: &str = "Earthbender Ascension";
const SAPLING_NURSERY: &str = "Sapling Nursery";
const TREEFOLK_TOKEN: &str = "Treefolk Token";
const LUMBERING_WORLDWAGON: &str = "Lumbering Worldwagon";
const MELTSTRIDERS_RESOLVE: &str = "Meltstrider's Resolve";
const ESPER_ORIGINS: &str = "Esper Origins";

/// Meltstrider's Resolve's fight: "up to one target creature an opponent
/// controls."
const MELTSTRIDER_TARGET: TargetSpec =
    TargetSpec::StandardV1(StandardTargetV1::UpToOneOpponentCreatureV1);

/// Earthbend's "target land you control" (wave C9a's filter).
const EARTHBEND_TARGET: TargetSpec = crate::eternal_cube_c9a_v1::BADGERMOLE_ETB_TARGET;

/// Earthbender Ascension's reflexive trigger: "put a +1/+1 counter on target
/// creature you control."
const ASCENSION_REFLEXIVE_TARGET: TargetSpec = TargetSpec::ControlledCreature;

/// Earthbender Ascension's reflexive trigger needs this many quest counters.
const ASCENSION_QUESTS: i32 = 4;

/// Effect leaves owned by this lane, carried as `EternalOpV1::PopularW11V1`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OpV1 {
    /// Demolition Field's ability: if target 0 is still a legal target,
    /// destroy it, then its controller may search, then the ability's
    /// controller may search. The searches are choices.
    DemolitionFieldV1,
    /// Earthbend `count` on target 0, a land its controller controls (Ba
    /// Sing Se's ability, Earthbender Ascension's enter trigger).
    EarthbendV1 { count: u8 },
    /// Earthbender Ascension's landfall: a quest counter on the exact source
    /// incarnation. When one is put there, if it then has four or more, the
    /// reflexive trigger is pending.
    AscensionQuestV1,
    /// Earthbender Ascension's reflexive trigger: if the enchantment has four
    /// or more quest counters (last known if it left), a +1/+1 counter on
    /// target 0, which gains trample until end of turn.
    AscensionReflexiveV1,
    /// Elven Passage's ability: records its controller's library, then the
    /// basic land search, then `ElvenPassageBeholdV1`.
    ElvenPassageV1,
    /// Elven Passage after its search: `library` is the controller's library
    /// before the search, so the card from it now on the battlefield is
    /// "that land". Offers to behold an Elf. A choice.
    ElvenPassageBeholdV1 { library: Vec<ObjectLinkV4> },
    /// One behold answer: reveal `elf` if it is a card in hand, then untap
    /// `land`.
    ElvenPassageUntapV1 {
        land: ObjectLinkV4,
        elf: ObjectLinkV4,
    },
    /// Sapling Nursery's ability: the Treefolk and Forests its controller
    /// controls gain indestructible until end of turn.
    NurseryIndestructibleV1,
    /// Meltstrider's Resolve's enter trigger: the enchanted creature (last
    /// known host if the Aura left) fights target 0, if one was chosen.
    MeltstriderFightV1,
    /// Esper Origins after its surveil and life gain: if the spell was cast
    /// from a graveyard, exile it, then put it onto the battlefield
    /// transformed under its owner's control with a finality counter.
    EsperOriginsReturnV1,
    /// Summon: Esper Maduin's chapter I: reveal the top card of your library;
    /// if it's a permanent card, put it into your hand.
    MaduinRevealV1,
    /// Summon: Esper Maduin's chapter III: other creatures you control get
    /// +2/+2 and gain trample until end of turn.
    MaduinTeamV1,
}

impl OpV1 {
    pub(crate) fn contains_player_choice(&self) -> bool {
        match *self {
            OpV1::DemolitionFieldV1 | OpV1::ElvenPassageV1 | OpV1::ElvenPassageBeholdV1 { .. } => {
                true
            }
            OpV1::EarthbendV1 { .. }
            | OpV1::AscensionQuestV1
            | OpV1::AscensionReflexiveV1
            | OpV1::ElvenPassageUntapV1 { .. }
            | OpV1::NurseryIndestructibleV1
            | OpV1::MeltstriderFightV1
            | OpV1::EsperOriginsReturnV1
            | OpV1::MaduinRevealV1
            | OpV1::MaduinTeamV1 => false,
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
        OpV1::ElvenPassageV1 => {
            elven_passage_search(state, continuation, path);
            Ok(false)
        }
        OpV1::ElvenPassageBeholdV1 { library } => {
            elven_passage_behold(state, continuation, library, path);
            Ok(false)
        }
        OpV1::EarthbendV1 { .. }
        | OpV1::AscensionQuestV1
        | OpV1::AscensionReflexiveV1
        | OpV1::ElvenPassageUntapV1 { .. }
        | OpV1::NurseryIndestructibleV1
        | OpV1::MeltstriderFightV1
        | OpV1::EsperOriginsReturnV1
        | OpV1::MaduinRevealV1
        | OpV1::MaduinTeamV1 => {
            let ctx = continuation.ctx.clone();
            execute(leaf, &ctx, state);
            Ok(false)
        }
    }
}

pub(crate) fn execute(leaf: &OpV1, ctx: &ExecCtx, state: &mut GameState) {
    match leaf {
        // Their searches and behold are choices: they run only in `drive`.
        OpV1::DemolitionFieldV1 | OpV1::ElvenPassageV1 | OpV1::ElvenPassageBeholdV1 { .. } => {
            halt(state, ctx.source)
        }
        OpV1::EarthbendV1 { count } => {
            crate::eternal_cube_c9a_v1::earthbend(ctx, state, EARTHBEND_TARGET, i32::from(*count))
        }
        OpV1::AscensionQuestV1 => ascension_quest(ctx, state),
        OpV1::AscensionReflexiveV1 => ascension_reflexive_resolve(ctx, state),
        OpV1::ElvenPassageUntapV1 { land, elf } => elven_passage_untap(ctx, state, *land, *elf),
        OpV1::NurseryIndestructibleV1 => nursery_indestructible(ctx, state),
        OpV1::MeltstriderFightV1 => meltstrider_fight(ctx, state),
        OpV1::EsperOriginsReturnV1 => esper_origins_return(ctx, state),
        OpV1::MaduinRevealV1 => maduin_reveal(ctx, state),
        OpV1::MaduinTeamV1 => maduin_team(ctx, state),
    }
}

fn halt(state: &mut GameState, source: ObjectId) {
    state.engine.halted = Some((
        crate::engine::UnsupportedMechanic::InvalidEffectContinuation,
        source,
    ));
}

fn link(state: &GameState, object: ObjectId) -> ObjectLinkV4 {
    ObjectLinkV4 {
        object,
        zone_change_count: state.objects.get(object).zone_change_count,
    }
}

/// Whether `link` names `object`'s current incarnation in `zone`.
fn live_in(state: &GameState, link: ObjectLinkV4, zone: Zone) -> bool {
    state
        .objects
        .try_get(link.object)
        .is_some_and(|live| live.zone == zone && live.zone_change_count == link.zone_change_count)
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

// ---- Ba Sing Se --------------------------------------------------------------------

/// Ba Sing Se's "{2}{G}, {T}: Earthbend 2. Activate only as a sorcery."
pub fn ba_sing_se() -> EffectOp {
    op(OpV1::EarthbendV1 { count: 2 })
}

// ---- Earthbender Ascension ---------------------------------------------------------

/// "Search your library for a basic land card, put it onto the battlefield
/// tapped, then shuffle." Finding nothing is legal (a hidden zone).
fn basic_land_to_battlefield_tapped() -> EffectOp {
    EffectOp::SearchLibraryCardsToDestination {
        player: PlayerRef::Controller,
        filter: LibraryCardFilter::BasicLand,
        max_targets: 1,
        destination: LibrarySearchDestinationV1::Battlefield { tapped: true },
    }
}

/// "When this enchantment enters, earthbend 2. Then search your library for
/// a basic land card, put it onto the battlefield tapped, then shuffle." The
/// trigger targets the land to earthbend; with no legal target it is removed
/// and nothing happens, and an illegal target on resolution makes the whole
/// ability not resolve (608.2b), search included.
fn ascension_etb() -> EffectOp {
    EffectOp::Sequence(vec![
        op(OpV1::EarthbendV1 { count: 2 }),
        basic_land_to_battlefield_tapped(),
    ])
}

/// "Landfall -- Whenever a land you control enters, put a quest counter on
/// this enchantment."
fn ascension_quest_trigger() -> EffectOp {
    op(OpV1::AscensionQuestV1)
}

/// "When you do, if it has four or more quest counters on it, put a +1/+1
/// counter on target creature you control. It gains trample until end of
/// turn."
fn ascension_reflexive() -> EffectOp {
    op(OpV1::AscensionReflexiveV1)
}

/// The exact enchantment incarnation the ability came from.
fn ability_source_link(ctx: &ExecCtx) -> Option<ObjectLinkV4> {
    ctx.ability_source_contract.map(|source| ObjectLinkV4 {
        object: source.source,
        zone_change_count: source.zone_change_count,
    })
}

fn ascension_quest(ctx: &ExecCtx, state: &mut GameState) {
    let Some(contract) = ctx.ability_source_contract else {
        return;
    };
    let Some(host) = ability_source_link(ctx) else {
        return;
    };
    // It left the battlefield: no counter is put on it, so the reflexive
    // trigger doesn't trigger.
    if !live_in(state, host, Zone::Battlefield) {
        return;
    }
    let before = counters::counter_count_at(state, host, CounterV1::Quest);
    if counters::add_counter(state, host.object, ctx.controller, CounterV1::Quest, 1).is_err() {
        halt(state, ctx.source);
        return;
    }
    let after = counters::counter_count_at(state, host, CounterV1::Quest);
    // "When you do": only once a quest counter was put on it; the
    // intervening "if" is checked as it triggers and again as it resolves.
    // Putting a named counter commits no event, so the trigger goes straight
    // to the pending triggers (Lich's Relic's shape).
    if after > before && after >= ASCENSION_QUESTS {
        let mut pending = crate::eternal_cards_v1::delayed_trigger(
            contract,
            ctx.controller,
            ascension_reflexive(),
        );
        pending.target_spec = ASCENSION_REFLEXIVE_TARGET;
        state.engine.pending_triggers.push(pending);
    }
}

fn ascension_reflexive_resolve(ctx: &ExecCtx, state: &mut GameState) {
    let Some(host) = ability_source_link(ctx) else {
        return;
    };
    // The retained counter row of a departed incarnation is its last known
    // information.
    if counters::counter_count_at(state, host, CounterV1::Quest) < ASCENSION_QUESTS {
        return;
    }
    let Some(creature) = legal_object_target(ctx, state, 0, ASCENSION_REFLEXIVE_TARGET) else {
        return;
    };
    if let Err(stop) = event::try_add_plus_one_counters(state, creature, ctx.controller, 1) {
        if let Err(crossed) = stop.into_crossing_v1() {
            crossed.settle_at(state, ctx.source);
        } else {
            halt(state, ctx.source);
        }
        return;
    }
    if state.objects.get(creature).zone == Zone::Battlefield {
        let live = state.objects.get(creature);
        let binding = EffectObjectBinding {
            object: creature,
            expected_zone: live.zone,
            expected_zone_change_count: live.zone_change_count,
        };
        crate::effect::install_temporary_boost(state, binding, 0, 0, Keywords::TRAMPLE);
    }
}

// ---- Elven Passage -----------------------------------------------------------------

/// Elven Passage's "{T}, Pay 1 life, Sacrifice this land: Search your library
/// for a basic land card, put it onto the battlefield tapped, then shuffle.
/// You may behold an Elf. If you do, untap that land."
pub fn elven_passage() -> EffectOp {
    op(OpV1::ElvenPassageV1)
}

fn elven_passage_search(state: &GameState, continuation: &mut EffectContinuation, path: Vec<u16>) {
    let player = continuation.ctx.controller;
    let library = state.players[player.index()]
        .library
        .iter()
        .map(|&card| link(state, card))
        .collect();
    let program = EffectOp::Sequence(vec![
        basic_land_to_battlefield_tapped(),
        op(OpV1::ElvenPassageBeholdV1 { library }),
    ]);
    continuation
        .frames
        .push(EffectFrame::Program { op: program, path });
}

/// The Elves `player` may behold: Elves they control, then Elf cards in their
/// hand. Both read the object's effective subtypes, so a changeling card in
/// hand counts as an Elf card (702.73a: changeling applies in every zone);
/// its printed subtypes alone would miss it.
fn elves_to_behold(state: &GameState, player: PlayerId) -> Vec<ObjectLinkV4> {
    let seat = &state.players[player.index()];
    let controlled = seat.battlefield.iter().copied().filter(|&object| {
        state.objects.get(object).controller == player
            && crate::engine::has_effective_subtype(state, object, Subtype::Elf)
    });
    let in_hand = seat
        .hand
        .iter()
        .copied()
        .filter(|&card| crate::engine::has_effective_subtype(state, card, Subtype::Elf));
    controlled
        .chain(in_hand)
        .map(|object| link(state, object))
        .collect()
}

fn elven_passage_behold(
    state: &GameState,
    continuation: &mut EffectContinuation,
    library: &[ObjectLinkV4],
    path: Vec<u16>,
) {
    let player = continuation.ctx.controller;
    // "That land": the card the search moved from the library onto the
    // battlefield. Nothing was found, or it went elsewhere: nothing to untap.
    let Some(land) = library.iter().find_map(|before| {
        let live = state.objects.try_get(before.object)?;
        (live.zone == Zone::Battlefield
            && live.zone_change_count > before.zone_change_count
            && live.controller == player
            && live.tapped)
            .then(|| link(state, before.object))
    }) else {
        return;
    };
    let elves = elves_to_behold(state, player);
    if elves.is_empty() {
        return;
    }
    // Option 0 declines; then each Elf they control, then each Elf card in
    // their hand.
    let options = std::iter::once(EffectOp::Sequence(Vec::new()))
        .chain(
            elves
                .into_iter()
                .map(|elf| op(OpV1::ElvenPassageUntapV1 { land, elf })),
        )
        .collect();
    continuation.frames.push(EffectFrame::Program {
        op: EffectOp::Choice {
            controller: PlayerRef::Controller,
            options,
        },
        path,
    });
}

fn elven_passage_untap(
    ctx: &ExecCtx,
    state: &mut GameState,
    land: ObjectLinkV4,
    elf: ObjectLinkV4,
) {
    if live_in(state, elf, Zone::Hand) {
        // spellbench-public-reveal: beholding reveals the chosen Elf card.
        if state
            .reveal_distinct_hand_card(ctx.controller.opponent(), ctx.controller, elf.object)
            .is_err()
        {
            halt(state, ctx.source);
            return;
        }
    } else if !live_in(state, elf, Zone::Battlefield) {
        // The chosen Elf can't change during the resolution.
        halt(state, ctx.source);
        return;
    }
    if live_in(state, land, Zone::Battlefield) {
        crate::engine::attempt_untap(state, land.object);
    }
}

// ---- Sapling Nursery ---------------------------------------------------------------

/// "Landfall -- Whenever a land you control enters, create a 3/4 green
/// Treefolk creature token with reach."
fn nursery_treefolk() -> EffectOp {
    EffectOp::CreateToken {
        token_def: crate::card_def::card_id_by_name(TREEFOLK_TOKEN)
            .expect("Sapling Nursery's Treefolk token"),
        controller: PlayerRef::Controller,
    }
}

/// Sapling Nursery's "{1}{G}, Exile this enchantment: Treefolk and Forests
/// you control gain indestructible until end of turn."
pub fn sapling_nursery() -> EffectOp {
    op(OpV1::NurseryIndestructibleV1)
}

/// The permanents are fixed as the ability resolves (611.2c); a Treefolk or
/// Forest that arrives later doesn't gain indestructible.
fn nursery_indestructible(ctx: &ExecCtx, state: &mut GameState) {
    let player = ctx.controller;
    let affected: Vec<EffectObjectBinding> = state.players[player.index()]
        .battlefield
        .iter()
        .copied()
        .filter(|&object| {
            let live = state.objects.get(object);
            live.zone == Zone::Battlefield
                && live.controller == player
                && (crate::engine::has_effective_subtype(state, object, Subtype::Treefolk)
                    || crate::engine::has_effective_subtype(state, object, Subtype::Forest))
        })
        .map(|object| EffectObjectBinding {
            object,
            expected_zone: Zone::Battlefield,
            expected_zone_change_count: state.objects.get(object).zone_change_count,
        })
        .collect();
    for binding in affected {
        crate::effect::install_temporary_boost(state, binding, 0, 0, Keywords::INDESTRUCTIBLE);
    }
}

// ---- Lumbering Worldwagon ----------------------------------------------------------

/// "Whenever this Vehicle enters or attacks, you may search your library for
/// a basic land card, put it onto the battlefield tapped, then shuffle."
fn worldwagon_search() -> EffectOp {
    crate::eternal_cards_v1::may_search(PlayerRef::Controller, basic_land_to_battlefield_tapped())
}

/// "This Vehicle's power is equal to the number of lands you control." A
/// characteristic-defining ability (604.3); the caller has checked that the
/// object's printed abilities apply.
pub(crate) fn characteristic_defining_power(state: &GameState, id: ObjectId) -> Option<i32> {
    let object = state.objects.try_get(id)?;
    if CARD_DEFS.get(usize::from(object.card_def))?.name != LUMBERING_WORLDWAGON {
        return None;
    }
    let controller = object.controller;
    let lands = state.players[controller.index()]
        .battlefield
        .iter()
        .filter(|&&permanent| {
            state.objects.get(permanent).controller == controller
                && crate::engine::object_has_type(state, permanent, CardType::Land)
        })
        .count();
    Some(i32::try_from(lands).unwrap_or(i32::MAX))
}

// ---- Meltstrider's Resolve ---------------------------------------------------------

/// "When this Aura enters, enchanted creature fights up to one target
/// creature an opponent controls."
fn meltstrider_fight_trigger() -> EffectOp {
    op(OpV1::MeltstriderFightV1)
}

fn is_meltstriders_resolve(card_def: u16) -> bool {
    CARD_DEFS
        .get(usize::from(card_def))
        .is_some_and(|def| def.name == MELTSTRIDERS_RESOLVE)
}

/// The creature the Aura enchants as its ability resolves: its current host
/// while it is the incarnation the ability came from, otherwise the host it
/// had when the ability triggered (608.2h).
fn enchanted_creature(ctx: &ExecCtx, state: &GameState) -> Option<ObjectLinkV4> {
    let contract = ctx.ability_source_contract?;
    let aura = ObjectLinkV4 {
        object: contract.source,
        zone_change_count: contract.zone_change_count,
    };
    if live_in(state, aura, Zone::Battlefield) {
        state.objects.get(aura.object).v4.attached_to
    } else {
        contract.attached_to
    }
}

/// Fight: each deals damage equal to its power to the other. If either is
/// no longer a creature on the battlefield, or the target is illegal, no
/// damage is dealt.
fn meltstrider_fight(ctx: &ExecCtx, state: &mut GameState) {
    let Some(host) = enchanted_creature(ctx, state) else {
        return;
    };
    if !live_in(state, host, Zone::Battlefield)
        || !crate::engine::object_has_type(state, host.object, CardType::Creature)
    {
        return;
    }
    // "Up to one": with no target chosen, there is nothing to fight.
    let Some(other) = legal_object_target(ctx, state, 0, MELTSTRIDER_TARGET) else {
        return;
    };
    if state.objects.get(other).zone != Zone::Battlefield
        || !crate::engine::object_has_type(state, other, CardType::Creature)
    {
        return;
    }
    let first = host.object;
    let first_power = crate::engine::effective_power(state, first).max(0);
    if first == other {
        // A creature fighting itself deals twice its power to itself.
        let Some(amount) = first_power.checked_mul(2) else {
            halt(state, ctx.source);
            return;
        };
        if amount > 0 {
            event::propose_and_commit(
                state,
                event::ProposedEvent::damage(first, Target::Object(first), amount),
            );
        }
        return;
    }
    let other_power = crate::engine::effective_power(state, other).max(0);
    let mut packets = Vec::with_capacity(2);
    if first_power > 0 {
        packets.push(event::ProposedEvent::damage(
            first,
            Target::Object(other),
            first_power,
        ));
    }
    if other_power > 0 {
        packets.push(event::ProposedEvent::damage(
            other,
            Target::Object(first),
            other_power,
        ));
    }
    event::propose_and_commit_batch(state, packets);
}

/// "Enchant creature you control": Meltstrider's Resolve is illegally
/// attached once its host is controlled by another player (704.5m).
pub(crate) fn aura_host_illegal(state: &GameState, aura: &crate::state::GameObject) -> bool {
    if aura.zone != Zone::Battlefield || !is_meltstriders_resolve(aura.card_def) {
        return false;
    }
    aura.v4.attached_to.is_some_and(|link| {
        state
            .objects
            .try_get(link.object)
            .is_some_and(|host| host.controller != aura.controller)
    })
}

/// "Enchanted creature ... can't be blocked by more than one creature."
/// `Some(1)` while an active Meltstrider's Resolve is attached to `attacker`.
pub(crate) fn maximum_blockers(state: &GameState, attacker: ObjectId) -> Option<usize> {
    crate::engine::attached_static_aura_profiles(state, attacker)
        .any(|(aura, _)| is_meltstriders_resolve(state.objects.get(aura).card_def))
        .then_some(1)
}

// ---- Esper Origins // Summon: Esper Maduin -----------------------------------------

/// Esper Origins: "Surveil 2. You gain 2 life. If this spell was cast from a
/// graveyard, exile it, then put it onto the battlefield transformed under
/// its owner's control with a finality counter on it."
pub fn esper_origins() -> EffectOp {
    EffectOp::Sequence(vec![
        EffectOp::Surveil {
            player: PlayerRef::Controller,
            count: 2,
        },
        EffectOp::GainLife {
            player: PlayerRef::Controller,
            amount: 2,
        },
        op(OpV1::EsperOriginsReturnV1),
    ])
}

/// Chapter I: "Reveal the top card of your library. If it's a permanent
/// card, put it into your hand."
pub fn maduin_one() -> EffectOp {
    op(OpV1::MaduinRevealV1)
}

/// Chapter II: "Add {G}{G}."
pub fn maduin_two() -> EffectOp {
    EffectOp::AddMana {
        player: PlayerRef::Controller,
        colors: vec![ManaColor::G, ManaColor::G],
    }
}

/// Chapter III: "Other creatures you control get +2/+2 and gain trample until
/// end of turn."
pub fn maduin_three() -> EffectOp {
    op(OpV1::MaduinTeamV1)
}

fn is_maduin_chapter(effect: &EffectOp) -> bool {
    *effect == maduin_one() || *effect == maduin_two() || *effect == maduin_three()
}

/// The resolving physical spell was cast from a graveyard: its stack
/// incarnation records the zone it was cast from. A copy was not cast.
fn cast_from_graveyard(state: &GameState, spell: ObjectId) -> bool {
    state.objects.try_get(spell).is_some_and(|live| {
        live.zone == Zone::Stack
            && live.spell_copy_origin.is_none()
            && live
                .v4
                .spell_cast_origin
                .is_some_and(|origin| origin.origin_zone == Zone::Graveyard)
    })
}

fn esper_origins_return(ctx: &ExecCtx, state: &mut GameState) {
    let spell = ctx.source;
    if !cast_from_graveyard(state, spell) {
        return;
    }
    let owner = state.objects.get(spell).owner;
    // "Exile it, then put it onto the battlefield transformed under its
    // owner's control."
    if event::try_propose_and_commit(state, ProposedEvent::zone_change(spell, Zone::Exile)).is_err()
        || state.engine.halted.is_some()
        || state.objects.get(spell).zone != Zone::Exile
    {
        return;
    }
    let exiled = link(state, spell);
    if event::try_propose_and_commit(
        state,
        ProposedEvent::transformed_battlefield_return(spell, 1, owner),
    )
    .is_err()
        || state.engine.halted.is_some()
    {
        return;
    }
    let live = state.objects.get(spell);
    if live.zone != Zone::Battlefield
        || live.v4.face_index != 1
        || exiled.zone_change_count.checked_add(1) != Some(live.zone_change_count)
    {
        return;
    }
    // "With a finality counter on it."
    add_finality_counter(state, spell, ctx.source);
}

/// One finality counter on the permanent `object` (scaled by counter
/// doublers, as `CreatureEffectV1::FinalityReturnedTarget` is).
fn add_finality_counter(state: &mut GameState, object: ObjectId, source: ObjectId) {
    let live = state.objects.get(object);
    let amount = crate::doubling_season_v48::counter_amount(
        state,
        object,
        live.controller,
        crate::doubling_season_v48::CounterOriginV48::Effect,
        1,
    );
    let before = live
        .v4
        .creature_upgrade
        .as_ref()
        .map_or(0, |upgrade| upgrade.finality);
    let total = amount
        .ok()
        .and_then(|amount| u16::try_from(amount).ok())
        .and_then(|amount| before.checked_add(amount));
    match total {
        Some(total) => {
            state
                .objects
                .get_mut(object)
                .v4
                .creature_upgrade
                .get_or_insert_with(Default::default)
                .finality = total;
        }
        None => halt(state, source),
    }
}

/// Esper Origins exiled itself and returned transformed while it resolved:
/// the resolved spell has already left the stack, so there is no departure
/// to its owner's graveyard or exile.
pub(crate) fn left_stack_while_resolving(state: &GameState, item: &StackItem) -> bool {
    if item.kind != StackItemKind::Spell || item.is_copy || item.inline_effect.is_some() {
        return false;
    }
    let Some(contract) = item.v4.source_contract else {
        return false;
    };
    state.objects.try_get(item.source).is_some_and(|live| {
        CARD_DEFS
            .get(usize::from(live.card_def))
            .is_some_and(|def| def.name == ESPER_ORIGINS)
            && (live.zone != Zone::Stack || live.zone_change_count != contract.zone_change_count)
    })
}

/// A permanent card (110.4a): artifact, creature, enchantment, land or
/// planeswalker. A card in a library has only its front face's types.
fn permanent_card(state: &GameState, card: ObjectId) -> bool {
    CARD_DEFS
        .get(usize::from(state.objects.get(card).card_def))
        .is_some_and(|def| {
            [
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
                CardType::Land,
                CardType::Planeswalker,
            ]
            .into_iter()
            .any(|kind| def.has_type(kind))
        })
}

fn maduin_reveal(ctx: &ExecCtx, state: &mut GameState) {
    let player = ctx.controller;
    let Some(&top) = state.players[player.index()].library.first() else {
        return;
    };
    // spellbench-public-reveal: chapter I reveals the top card to both players.
    for observer in [PlayerId::P0, PlayerId::P1] {
        state.reveal_library_top(observer, player, 1);
    }
    if permanent_card(state, top) {
        // The revealed card stays known in its owner's hand.
        let _ = event::try_propose_and_commit(
            state,
            ProposedEvent::zone_change_preserving_known_identity(top, Zone::Hand),
        );
    }
}

/// The creatures are fixed as the chapter resolves (611.2c). "Other" leaves
/// out the Saga incarnation the chapter came from; if it has left the
/// battlefield, every creature its controller controls gets the bonus.
fn maduin_team(ctx: &ExecCtx, state: &mut GameState) {
    let player = ctx.controller;
    let saga = ability_source_link(ctx);
    let affected: Vec<EffectObjectBinding> = state.players[player.index()]
        .battlefield
        .iter()
        .copied()
        .filter(|&object| {
            let live = state.objects.get(object);
            live.zone == Zone::Battlefield
                && live.controller == player
                && crate::engine::object_has_type(state, object, CardType::Creature)
                && saga
                    != Some(ObjectLinkV4 {
                        object,
                        zone_change_count: live.zone_change_count,
                    })
        })
        .map(|object| EffectObjectBinding {
            object,
            expected_zone: Zone::Battlefield,
            expected_zone_change_count: state.objects.get(object).zone_change_count,
        })
        .collect();
    for binding in affected {
        crate::effect::install_temporary_boost(state, binding, 2, 2, Keywords::TRAMPLE);
    }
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

const EARTHBENDER_ASCENSION_TRIGGERS: [TriggeredAbilityDef; 2] = [
    triggered(TriggerCondition::Etb, ascension_etb),
    triggered(
        TriggerCondition::ControlledLandEnters,
        ascension_quest_trigger,
    ),
];

const SAPLING_NURSERY_TRIGGERS: [TriggeredAbilityDef; 1] = [triggered(
    TriggerCondition::ControlledLandEnters,
    nursery_treefolk,
)];

const LUMBERING_WORLDWAGON_TRIGGERS: [TriggeredAbilityDef; 2] = [
    triggered(TriggerCondition::Etb, worldwagon_search),
    triggered(TriggerCondition::Attacks, worldwagon_search),
];

const MELTSTRIDERS_RESOLVE_TRIGGERS: [TriggeredAbilityDef; 1] =
    [triggered(TriggerCondition::Etb, meltstrider_fight_trigger)];

pub(crate) fn triggers_for(name: &str) -> &'static [TriggeredAbilityDef] {
    match name {
        SAZHS_CHOCOBO => &SAZHS_CHOCOBO_TRIGGERS,
        MIGHTFORM_HARMONIZER => &MIGHTFORM_HARMONIZER_TRIGGERS,
        EARTHBENDER_ASCENSION => &EARTHBENDER_ASCENSION_TRIGGERS,
        SAPLING_NURSERY => &SAPLING_NURSERY_TRIGGERS,
        LUMBERING_WORLDWAGON => &LUMBERING_WORLDWAGON_TRIGGERS,
        MELTSTRIDERS_RESOLVE => &MELTSTRIDERS_RESOLVE_TRIGGERS,
        _ => &[],
    }
}

/// Earthbend's delayed "return it to the battlefield tapped" trigger.
fn is_earthbend_return(effect: &EffectOp) -> bool {
    matches!(
        effect,
        EffectOp::StandardV1(StandardOpV1::EternalV1(EternalOpV1::C9aV1(
            C9aOpV1::EarthbendReturnV1 { .. }
        )))
    )
}

/// Queued triggers owned by this lane's cards: earthbend's delayed returns
/// and Earthbender Ascension's reflexive trigger.
pub(crate) fn delayed_effect_matches(name: &str, effect: &EffectOp) -> bool {
    match name {
        BA_SING_SE => is_earthbend_return(effect),
        EARTHBENDER_ASCENSION => is_earthbend_return(effect) || *effect == ascension_reflexive(),
        _ => false,
    }
}

pub(crate) fn trigger_target_spec(name: &str, effect: &EffectOp) -> Option<TargetSpec> {
    match name {
        MIGHTFORM_HARMONIZER if *effect == harmonizer_double_power() => {
            Some(TargetSpec::ControlledCreature)
        }
        EARTHBENDER_ASCENSION if *effect == ascension_etb() => Some(EARTHBEND_TARGET),
        EARTHBENDER_ASCENSION if *effect == ascension_quest_trigger() => Some(TargetSpec::None),
        EARTHBENDER_ASCENSION if *effect == ascension_reflexive() => {
            Some(ASCENSION_REFLEXIVE_TARGET)
        }
        BA_SING_SE | EARTHBENDER_ASCENSION if is_earthbend_return(effect) => Some(TargetSpec::None),
        SAPLING_NURSERY if *effect == nursery_treefolk() => Some(TargetSpec::None),
        LUMBERING_WORLDWAGON if *effect == worldwagon_search() => Some(TargetSpec::None),
        MELTSTRIDERS_RESOLVE if *effect == meltstrider_fight_trigger() => Some(MELTSTRIDER_TARGET),
        // Summon: Esper Maduin's chapter abilities (the back face's Saga).
        ESPER_ORIGINS if is_maduin_chapter(effect) => Some(TargetSpec::None),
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
