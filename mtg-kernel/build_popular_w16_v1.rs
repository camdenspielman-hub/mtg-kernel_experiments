//! Card hooks for the December 2026 Standard top-10 lane w16: Dimir Reanimator.
//! Cards: Deceit, Theorix Charm, Uldaros Theorix, Winternight Stories, Doomsday Excruciator.
//!
//! Uldaros Theorix has only flying here; its entry trigger is runtime-only
//! (`popular_w16_v1::triggers_for`).
//!
//! `build_standard_top10_v1` consults every function here for every card,
//! so each function answers only for this lane's cards and returns its
//! default for every other name. Edit only this lane's cards.
#![allow(dead_code)]

use super::standard_lands::StandardLandFields;
#[allow(unused_imports)]
use super::{AbilityCostRecipe, AbilityEffectRecipe, ActivatedAbilityRecipe, Special};

/// Theorix Charm's first mode is its printed program (Spell Pierce's
/// counter); the other two are `mode2_for` and `mode3_for`. Winternight
/// Stories' harmonize cost is `flashback_cost_for`.
pub(super) fn special_for(name: &str) -> Option<Special> {
    match name {
        "Theorix Charm" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::NoncreatureSpellOnStack",
            program: "crate::popular_w16_v1::theorix_counter",
        }),
        "Winternight Stories" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::None",
            program: "crate::popular_w16_v1::winternight_stories",
        }),
        _ => None,
    }
}

pub(super) fn keywords_for(name: &str) -> &'static [&'static str] {
    match name {
        "Uldaros Theorix" => &["Keywords::FLYING"],
        _ => &[],
    }
}

pub(super) fn activated_ability_recipes_for(_name: &str) -> &'static [ActivatedAbilityRecipe] {
    &[]
}

pub(super) fn trigger_recipe_for(name: &str) -> &'static str {
    match name {
        "Deceit" => "evoke:ub_ub;etb_if_uu_spent:up_to_one_other_target_nonland_permanent:return_to_owners_hand;etb_if_bb_spent:target_opponent:reveal_hand_choose_nonland_discard;etb_if_evoked:sacrifice_source",
        "Theorix Charm" => "spell:choose_one:counter_noncreature_spell_unless_pays_2|target_creature_minus_2_minus_2_eot|mill_3_then_draw_1",
        "Winternight Stories" => "spell:draw_3_then_discard_2_unless_discard_creature_card;harmonize:4U_tap_up_to_one_creature_reduce_generic_by_power",
        "Uldaros Theorix" => "flying;etb_if_cast:up_to_one_target_nonland_card_of_each_card_type_in_your_graveyard:exile_then_copy:cast_any_copies_free_total_mana_value_6:permanent_copies_become_tokens",
        _ => "",
    }
}

/// Deceit's Evoke {U/B}{U/B} (Vibrance's and Wistfulness's hybrid evoke
/// shape).
pub(super) fn alt_cost_for(name: &str) -> &'static str {
    match name {
        "Deceit" => "Some(AltCostDef { components: &[CostComponent::Mana(Cost { pips: &[Pip::Hybrid(ManaColor::U, ManaColor::B), Pip::Hybrid(ManaColor::U, ManaColor::B)], generic: 0, x_count: 0 })], condition: AltCostCondition::Always })",
        _ => "None",
    }
}

pub(super) fn mode2_for(name: &str) -> &'static str {
    match name {
        "Theorix Charm" => concat!(
            "Some(ModeDef { target_spec: TargetSpec::Creature, ",
            "effect: crate::popular_w16_v1::theorix_shrink })"
        ),
        _ => "None",
    }
}

pub(super) fn mode3_for(name: &str) -> &'static str {
    match name {
        "Theorix Charm" => concat!(
            "Some(ModeDef { target_spec: TargetSpec::None, ",
            "effect: crate::popular_w16_v1::theorix_mill })"
        ),
        _ => "None",
    }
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

/// Winternight Stories' harmonize cost, carried as its flashback cost
/// (`popular_w16_v1::has_harmonize`).
pub(super) fn flashback_cost_for(name: &str) -> Option<&'static str> {
    match name {
        "Winternight Stories" => Some("{4}{U}"),
        _ => None,
    }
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
