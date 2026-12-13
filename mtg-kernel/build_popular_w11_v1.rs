//! Card hooks for the December 2026 Standard top-10 lane w11: Mono-Green Landfall (and the shared Meltstrider's Resolve).
//! Cards: Ba Sing Se, Demolition Field, Earthbender Ascension, Elven Passage, Esper Origins, Lumbering Worldwagon, Mightform Harmonizer, Mossborn Hydra, Sapling Nursery, Sazh's Chocobo, Meltstrider's Resolve, Pawpatch Formation, Warg Tactics, Treefolk Token.
//!
//! `build_standard_top10_v1` consults every function here for every card,
//! so each function answers only for this lane's cards and returns its
//! default for every other name. Edit only this lane's cards.
#![allow(dead_code)]

use super::standard_lands::StandardLandFields;
#[allow(unused_imports)]
use super::{AbilityCostRecipe, AbilityEffectRecipe, ActivatedAbilityRecipe, Special};

/// Meltstrider's Resolve: "Enchant creature you control". The Aura spell
/// targets a creature its caster controls and enters attached to it; its
/// "+0/+2" is `attachment_for` below. Losing control of the host is the
/// state-based action in `popular_w11_v1::aura_host_illegal`.
///
/// Esper Origins: "Surveil 2. You gain 2 life. If this spell was cast from a
/// graveyard, exile it, then put it onto the battlefield transformed under
/// its owner's control with a finality counter on it." Its flashback {3}{G}
/// is `flashback_cost_for`; its back face, the Saga creature Summon: Esper
/// Maduin, is `transform_face_for` and `saga_for`.
pub(super) fn special_for(name: &str) -> Option<Special> {
    match name {
        "Esper Origins" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::None",
            program: "crate::popular_w11_v1::esper_origins",
        }),
        "Meltstrider's Resolve" => Some(Special::Program {
            target: "ControlledCreature",
            recipe: "PutSourceOntoBattlefieldAttachedToTarget(Target0);enchant_creature_you_control",
            effect: "EffectOp::PutSourceOntoBattlefieldAttachedToTarget { target: ObjectRef::Target(0) }",
            mode2: None,
        }),
        _ => None,
    }
}

/// The Treefolk token Sapling Nursery creates: "3/4 green Treefolk creature
/// token with reach".
pub(super) fn keywords_for(name: &str) -> &'static [&'static str] {
    match name {
        "Treefolk Token" => &["Keywords::REACH"],
        _ => &[],
    }
}

/// Demolition Field: "{2}, {T}, Sacrifice this land: Destroy target
/// nonbasic land an opponent controls. That land's controller may search
/// their library for a basic land card, put it onto the battlefield, then
/// shuffle. You may search your library for a basic land card, put it onto
/// the battlefield, then shuffle." Its "{T}: Add {C}." is the primary mana
/// ability (`mana_ability` with `produces_mana: ["C"]`).
const DEMOLITION_FIELD: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[
        AbilityCostRecipe::ManaCost("{2}"),
        AbilityCostRecipe::Tap,
        AbilityCostRecipe::SacrificeSelf,
    ],
    effect: AbilityEffectRecipe::StandardProgram("crate::popular_w11_v1::demolition_field"),
    activation_zone: "Battlefield",
    sorcery_speed_only: false,
    target_spec: "StandardV1(crate::standard_cards_v1::StandardTargetV1::OpponentNonbasicLandV1)",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

/// Ba Sing Se: "{2}{G}, {T}: Earthbend 2. Activate only as a sorcery."
/// Earthbend targets a land you control (wave C9a's filter). Its "{T}: Add
/// {G}." is the primary mana ability.
const BA_SING_SE: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[AbilityCostRecipe::ManaCost("{2}{G}"), AbilityCostRecipe::Tap],
    effect: AbilityEffectRecipe::StandardProgram("crate::popular_w11_v1::ba_sing_se"),
    activation_zone: "Battlefield",
    sorcery_speed_only: true,
    target_spec: "StandardV1(crate::standard_cards_v1::StandardTargetV1::C9aV1(crate::eternal_cube_c9a_v1::targets::C9aTargetV1::ControlledLandV1))",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

/// Elven Passage: "{T}, Pay 1 life, Sacrifice this land: Search your library
/// for a basic land card, put it onto the battlefield tapped, then shuffle.
/// You may behold an Elf. If you do, untap that land."
const ELVEN_PASSAGE: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[
        AbilityCostRecipe::Tap,
        AbilityCostRecipe::PayLife(1),
        AbilityCostRecipe::SacrificeSelf,
    ],
    effect: AbilityEffectRecipe::StandardProgram("crate::popular_w11_v1::elven_passage"),
    activation_zone: "Battlefield",
    sorcery_speed_only: false,
    target_spec: "None",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

/// Sapling Nursery: "{1}{G}, Exile this enchantment: Treefolk and Forests
/// you control gain indestructible until end of turn."
const SAPLING_NURSERY: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[
        AbilityCostRecipe::ManaCost("{1}{G}"),
        AbilityCostRecipe::ExileSelf,
    ],
    effect: AbilityEffectRecipe::StandardProgram("crate::popular_w11_v1::sapling_nursery"),
    activation_zone: "Battlefield",
    sorcery_speed_only: false,
    target_spec: "None",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

/// Lumbering Worldwagon: "Crew 4", the shared Vehicle animation.
const LUMBERING_WORLDWAGON: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[AbilityCostRecipe::Crew(4)],
    effect: AbilityEffectRecipe::StandardProgram("crate::standard_cards_v1::crew_animation"),
    activation_zone: "Battlefield",
    sorcery_speed_only: false,
    target_spec: "None",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

pub(super) fn activated_ability_recipes_for(name: &str) -> &'static [ActivatedAbilityRecipe] {
    match name {
        "Demolition Field" => &DEMOLITION_FIELD,
        "Ba Sing Se" => &BA_SING_SE,
        "Elven Passage" => &ELVEN_PASSAGE,
        "Sapling Nursery" => &SAPLING_NURSERY,
        "Lumbering Worldwagon" => &LUMBERING_WORLDWAGON,
        _ => &[],
    }
}

pub(super) fn trigger_recipe_for(name: &str) -> &'static str {
    match name {
        // Mossborn Hydra keeps its ungated FDN recipe, trigger, trample and
        // entry counter (build.rs, trigger.rs), all keyed by name.
        "Sazh's Chocobo" => "controlled_land_enters:plus_one_counter_on_bound_source:1",
        "Mightform Harmonizer" => concat!(
            "controlled_land_enters:target_controlled_creature:double_power_until_end_of_turn;",
            "warp_2G:beginning_next_end_step_exile:cast_from_exile_later_turn"
        ),
        "Demolition Field" => concat!(
            "mana:c;",
            "activated_2_T_sacrifice_self:destroy_target_opponent_nonbasic_land:",
            "that_lands_controller_may_search_basic_land_to_battlefield_then_shuffle:",
            "then_controller_may_search_basic_land_to_battlefield_then_shuffle"
        ),
        "Ba Sing Se" => concat!(
            "enters_tapped_unless_controls_basic_land;mana:g;",
            "activated_2G_T_sorcery:earthbend_2_target_controlled_land_0_0_haste_still_land_",
            "plus1_counters_return_tapped_on_die_or_exile"
        ),
        "Earthbender Ascension" => concat!(
            "etb:earthbend_2_target_controlled_land_0_0_haste_still_land_plus1_counters_",
            "return_tapped_on_die_or_exile:then_search_basic_land_to_battlefield_tapped_then_shuffle;",
            "controlled_land_enters:quest_counter_on_self:",
            "reflexive_if_4_quest:plus1_counter_target_controlled_creature_trample_until_end_of_turn"
        ),
        "Elven Passage" => concat!(
            "activated_T_pay_1_life_sacrifice_self:search_basic_land_to_battlefield_tapped_then_shuffle:",
            "may_behold_elf_controlled_or_revealed_from_hand:untap_that_land"
        ),
        "Sapling Nursery" => concat!(
            "affinity_for_forests;",
            "controlled_land_enters:create_token:Treefolk Token;",
            "activated_1G_exile_self:controlled_treefolk_and_forests_at_resolution_",
            "gain_indestructible_until_end_of_turn"
        ),
        "Lumbering Worldwagon" => concat!(
            "etb_or_attacks:may_search_basic_land_to_battlefield_tapped_then_shuffle;",
            "crew_4"
        ),
        "Meltstrider's Resolve" => {
            "etb:enchanted_creature_last_known_host_fights_up_to_one_target_opponent_creature"
        }
        "Esper Origins" => concat!(
            "spell:surveil_2:gain_2_life:if_cast_from_graveyard_exile_it_then_",
            "owner_battlefield_transformed_with_finality_counter;flashback_3G;",
            "back_face_saga:chapter_1_reveal_top_permanent_card_to_hand:",
            "chapter_2_add_GG:chapter_3_other_controlled_creatures_plus2_plus2_trample_",
            "until_end_of_turn"
        ),
        _ => "",
    }
}

pub(super) fn alt_cost_for(name: &str) -> &'static str {
    match name {
        // Warp {2}{G}.
        "Mightform Harmonizer" => "Some(AltCostDef { components: &[CostComponent::Mana(Cost { pips: &[Pip::Colored(ManaColor::G)], generic: 2, x_count: 0 })], condition: AltCostCondition::WarpFromHand })",
        _ => "None",
    }
}

pub(super) fn mode2_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn mode3_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn additional_modes_for(_name: &str) -> &'static str {
    "&[]"
}

pub(super) fn optional_additional_cost_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn additional_cost_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn kicker_cost_for(_name: &str) -> Option<&'static str> {
    None
}

/// Esper Origins: "Flashback {3}{G}".
pub(super) fn flashback_cost_for(name: &str) -> Option<&'static str> {
    (name == "Esper Origins").then_some("{3}{G}")
}

/// Summon: Esper Maduin, Esper Origins' back face: "I -- Reveal the top card
/// of your library. If it's a permanent card, put it into your hand. II --
/// Add {G}{G}. III -- Other creatures you control get +2/+2 and gain trample
/// until end of turn." The chapters belong to the back face only
/// (`CardDef::saga_for_face`): the front face is a sorcery.
pub(super) fn saga_for(name: &str) -> &'static str {
    match name {
        "Esper Origins" => "Some(SagaDef { chapter_effects: &[crate::popular_w11_v1::maduin_one, crate::popular_w11_v1::maduin_two, crate::popular_w11_v1::maduin_three] })",
        _ => "None",
    }
}

/// "Summon: Esper Maduin", a 4/4 green Enchantment Creature -- Saga
/// Elemental (color indicator green, no mana cost).
pub(super) fn transform_face_for(name: &str) -> &'static str {
    match name {
        "Esper Origins" => "Some(TransformFaceDef { name: \"Summon: Esper Maduin\", types: &[CardType::Enchantment, CardType::Creature], subtypes: &[Subtype::Saga, Subtype::Elemental], colors: &[ManaColor::G], power: Some(4), toughness: Some(4), keywords: Keywords::NONE })",
        _ => "None",
    }
}

pub(super) fn transform_face_name_for(name: &str) -> Option<&'static str> {
    (name == "Esper Origins").then_some("Summon: Esper Maduin")
}

pub(super) fn activated_ability_face_for(_name: &str, _index: usize) -> Option<u8> {
    None
}

pub(super) fn object_name_for(_name: &str) -> Option<&'static str> {
    None
}

pub(super) fn enters_with_plus_one_counters_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn ward_cost_for(_name: &str) -> &'static str {
    "None"
}

/// Sapling Nursery: "Affinity for Forests (This spell costs {1} less to
/// cast for each Forest you control.)"
pub(super) fn generic_cost_reduction_for(name: &str) -> &'static str {
    match name {
        "Sapling Nursery" => "Some(GenericCostReductionDef { generic_per_count: 1, count: DynamicCountDef::ControllerBattlefieldSubtype(Subtype::Forest) })",
        _ => "None",
    }
}

/// Meltstrider's Resolve: "Enchanted creature gets +0/+2".
pub(super) fn attachment_for(name: &str) -> &'static str {
    match name {
        "Meltstrider's Resolve" => "Some(AttachmentDef::AuraCreatureStatic(AuraCreatureStaticDef { power: 0, toughness: 2, keywords: Keywords::NONE, per_controlled_subtype: None }))",
        _ => "None",
    }
}

pub(super) fn mana_ability_def_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn game_outcome_protection_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn minimum_blockers_for(_name: &str) -> Option<u8> {
    None
}

pub(super) fn combat_static_rules_for(_name: &str) -> &'static str {
    "CombatStaticRulesDef::NONE"
}

/// Static abilities implemented in `popular_w11_v1`, named for the catalog
/// identity.
pub(super) fn standard_static_recipe_for(name: &str) -> &'static str {
    match name {
        // "This Vehicle's power is equal to the number of lands you control."
        "Lumbering Worldwagon" => "cda_power:controlled_lands",
        // "... and can't be blocked by more than one creature."
        "Meltstrider's Resolve" => "enchanted_creature_cant_be_blocked_by_more_than_one",
        _ => "",
    }
}

pub(super) fn primary_mana_ability_colors(_name: &str) -> Option<Vec<&'static str>> {
    None
}

pub(super) fn additional_mana_abilities(_name: &str) -> Option<String> {
    None
}

pub(super) fn land_fields(name: &str, fields: &mut StandardLandFields) {
    // Ba Sing Se: "This land enters tapped unless you control a basic land."
    if name == "Ba Sing Se" {
        fields.enters_tapped_unless_controller =
            "Some(EntersTappedUnlessControllerDef::ControlsBasicLandV1)".to_string();
    }
}
