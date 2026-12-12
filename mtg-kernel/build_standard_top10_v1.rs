//! Card hooks for the December 2026 Standard top-10 lanes (w11 to w16).
//! build.rs consults this module once per hook, ahead of the older
//! popular lanes; each lane module answers only for its own cards.

use super::standard_lands::StandardLandFields;
use super::{ActivatedAbilityRecipe, Special};

macro_rules! first_some {
    ($hook:ident ( $($arg:expr),* )) => {
        None
            .or_else(|| super::build_popular_w11_v1::$hook($($arg),*))
            .or_else(|| super::build_popular_w12_v1::$hook($($arg),*))
            .or_else(|| super::build_popular_w13_v1::$hook($($arg),*))
            .or_else(|| super::build_popular_w14_v1::$hook($($arg),*))
            .or_else(|| super::build_popular_w15_v1::$hook($($arg),*))
            .or_else(|| super::build_popular_w16_v1::$hook($($arg),*))
    };
}

macro_rules! first_not {
    ($sentinel:expr, $hook:ident ( $($arg:expr),* )) => {{
        let mut value = $sentinel;
        for candidate in [super::build_popular_w11_v1::$hook($($arg),*), super::build_popular_w12_v1::$hook($($arg),*), super::build_popular_w13_v1::$hook($($arg),*), super::build_popular_w14_v1::$hook($($arg),*), super::build_popular_w15_v1::$hook($($arg),*), super::build_popular_w16_v1::$hook($($arg),*)] {
            if candidate != $sentinel {
                value = candidate;
                break;
            }
        }
        value
    }};
}

pub(super) fn special_for(name: &str) -> Option<Special> {
    first_some!(special_for(name))
}

pub(super) fn keywords_for(name: &str) -> Vec<&'static str> {
    let mut keywords = Vec::new();
    keywords.extend_from_slice(super::build_popular_w11_v1::keywords_for(name));
    keywords.extend_from_slice(super::build_popular_w12_v1::keywords_for(name));
    keywords.extend_from_slice(super::build_popular_w13_v1::keywords_for(name));
    keywords.extend_from_slice(super::build_popular_w14_v1::keywords_for(name));
    keywords.extend_from_slice(super::build_popular_w15_v1::keywords_for(name));
    keywords.extend_from_slice(super::build_popular_w16_v1::keywords_for(name));
    keywords
}

pub(super) fn activated_ability_recipes_for(name: &str) -> &'static [ActivatedAbilityRecipe] {
    for lookup in [super::build_popular_w11_v1::activated_ability_recipes_for, super::build_popular_w12_v1::activated_ability_recipes_for, super::build_popular_w13_v1::activated_ability_recipes_for, super::build_popular_w14_v1::activated_ability_recipes_for, super::build_popular_w15_v1::activated_ability_recipes_for, super::build_popular_w16_v1::activated_ability_recipes_for] {
        let recipes = lookup(name);
        if !recipes.is_empty() {
            return recipes;
        }
    }
    &[]
}

pub(super) fn trigger_recipe_for(name: &str) -> &'static str {
    first_not!("", trigger_recipe_for(name))
}

pub(super) fn alt_cost_for(name: &str) -> &'static str {
    first_not!("None", alt_cost_for(name))
}

pub(super) fn mode2_for(name: &str) -> &'static str {
    first_not!("None", mode2_for(name))
}

pub(super) fn mode3_for(name: &str) -> &'static str {
    first_not!("None", mode3_for(name))
}

pub(super) fn additional_modes_for(name: &str) -> &'static str {
    first_not!("&[]", additional_modes_for(name))
}

pub(super) fn optional_additional_cost_for(name: &str) -> &'static str {
    first_not!("None", optional_additional_cost_for(name))
}

pub(super) fn additional_cost_for(name: &str) -> &'static str {
    first_not!("None", additional_cost_for(name))
}

pub(super) fn saga_for(name: &str) -> &'static str {
    first_not!("None", saga_for(name))
}

pub(super) fn transform_face_for(name: &str) -> &'static str {
    first_not!("None", transform_face_for(name))
}

pub(super) fn enters_with_plus_one_counters_for(name: &str) -> &'static str {
    first_not!("None", enters_with_plus_one_counters_for(name))
}

pub(super) fn ward_cost_for(name: &str) -> &'static str {
    first_not!("None", ward_cost_for(name))
}

pub(super) fn generic_cost_reduction_for(name: &str) -> &'static str {
    first_not!("None", generic_cost_reduction_for(name))
}

pub(super) fn attachment_for(name: &str) -> &'static str {
    first_not!("None", attachment_for(name))
}

pub(super) fn mana_ability_def_for(name: &str) -> &'static str {
    first_not!("None", mana_ability_def_for(name))
}

pub(super) fn game_outcome_protection_for(name: &str) -> &'static str {
    first_not!("None", game_outcome_protection_for(name))
}

pub(super) fn combat_static_rules_for(name: &str) -> &'static str {
    first_not!("CombatStaticRulesDef::NONE", combat_static_rules_for(name))
}

pub(super) fn standard_static_recipe_for(name: &str) -> &'static str {
    first_not!("", standard_static_recipe_for(name))
}

pub(super) fn kicker_cost_for(name: &str) -> Option<&'static str> {
    first_some!(kicker_cost_for(name))
}

pub(super) fn transform_face_name_for(name: &str) -> Option<&'static str> {
    first_some!(transform_face_name_for(name))
}

pub(super) fn object_name_for(name: &str) -> Option<&'static str> {
    first_some!(object_name_for(name))
}

pub(super) fn minimum_blockers_for(name: &str) -> Option<u8> {
    first_some!(minimum_blockers_for(name))
}

pub(super) fn primary_mana_ability_colors(name: &str) -> Option<Vec<&'static str>> {
    first_some!(primary_mana_ability_colors(name))
}

pub(super) fn additional_mana_abilities(name: &str) -> Option<String> {
    first_some!(additional_mana_abilities(name))
}

pub(super) fn activated_ability_face_for(name: &str, index: usize) -> Option<u8> {
    first_some!(activated_ability_face_for(name, index))
}

/// `Some(FlashbackDef { .. })` source for a lane card whose flashback cost
/// is a plain mana cost.
pub(super) fn flashback_for(name: &str) -> Option<String> {
    let cost: Option<&'static str> = first_some!(flashback_cost_for(name));
    cost.map(|cost| {
        let (pips, generic, x_count) = super::parse_cost(cost);
        format!(
            "Some(FlashbackDef {{ cost: &[CostComponent::Mana(Cost {{ pips: &[{}], generic: {generic}, x_count: {x_count} }})] }})",
            pips.join(", ")
        )
    })
}

/// The December land fields (lane w05), then each Standard lane's edits.
pub(super) fn land_fields(name: &str, executable: bool) -> StandardLandFields {
    let mut fields = super::build_popular_w05_v1::land_fields(name, executable);
    if executable {
        super::build_popular_w11_v1::land_fields(name, &mut fields);
        super::build_popular_w12_v1::land_fields(name, &mut fields);
        super::build_popular_w13_v1::land_fields(name, &mut fields);
        super::build_popular_w14_v1::land_fields(name, &mut fields);
        super::build_popular_w15_v1::land_fields(name, &mut fields);
        super::build_popular_w16_v1::land_fields(name, &mut fields);
    }
    fields
}
