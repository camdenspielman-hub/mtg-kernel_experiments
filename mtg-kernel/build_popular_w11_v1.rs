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

pub(super) fn special_for(_name: &str) -> Option<Special> {
    None
}

pub(super) fn keywords_for(_name: &str) -> &'static [&'static str] {
    &[]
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

pub(super) fn activated_ability_recipes_for(name: &str) -> &'static [ActivatedAbilityRecipe] {
    match name {
        "Demolition Field" => &DEMOLITION_FIELD,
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

pub(super) fn flashback_cost_for(_name: &str) -> Option<&'static str> {
    None
}

pub(super) fn saga_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn transform_face_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn transform_face_name_for(_name: &str) -> Option<&'static str> {
    None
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

pub(super) fn generic_cost_reduction_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn attachment_for(_name: &str) -> &'static str {
    "None"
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

pub(super) fn standard_static_recipe_for(_name: &str) -> &'static str {
    ""
}

pub(super) fn primary_mana_ability_colors(_name: &str) -> Option<Vec<&'static str>> {
    None
}

pub(super) fn additional_mana_abilities(_name: &str) -> Option<String> {
    None
}

pub(super) fn land_fields(_name: &str, _fields: &mut StandardLandFields) {}
