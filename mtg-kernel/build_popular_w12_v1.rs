//! Card hooks for the December 2026 Standard top-10 lane w12: Selesnya Aggro counters, Gene Pollinator and The Ooze.
//! Cards: Bejeweled Warg, Gene Pollinator, Guiding Hydra, Michelangelo, Weirdness to 11, Practiced Offense, The Ooze, Arachne, Psionic Weaver, Leatherhead, Swamp Stalker, Guerrilla Gorilla, Mutagen Token.
//!
//! `build_standard_top10_v1` consults every function here for every card,
//! so each function answers only for this lane's cards and returns its
//! default for every other name. Edit only this lane's cards.
#![allow(dead_code)]

use super::standard_lands::StandardLandFields;
#[allow(unused_imports)]
use super::{AbilityCostRecipe, AbilityEffectRecipe, ActivatedAbilityRecipe, Special};

/// Practiced Offense takes "target player" then "target creature"
/// (Flame of Anor's two-slot filter). Guiding Hydra's spell program puts it
/// onto the battlefield with its announced X +1/+1 counters (Walking
/// Ballista's program).
pub(super) fn special_for(name: &str) -> Option<Special> {
    match name {
        "Practiced Offense" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::StandardV1(crate::standard_cards_v1::StandardTargetV1::PlayerThenCreatureV1)",
            program: "crate::popular_w12_v1::practiced_offense",
        }),
        "Guiding Hydra" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::None",
            program: "crate::popular_w12_v1::guiding_hydra",
        }),
        _ => None,
    }
}

pub(super) fn keywords_for(name: &str) -> &'static [&'static str] {
    match name {
        "Bejeweled Warg" => &["Keywords::TRAMPLE"],
        _ => &[],
    }
}

/// Mutagen token: "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on
/// target creature. Activate only as a sorcery."
const MUTAGEN: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[
        AbilityCostRecipe::Mana {
            colored: None,
            generic: 1,
        },
        AbilityCostRecipe::Tap,
        AbilityCostRecipe::SacrificeSelf,
    ],
    effect: AbilityEffectRecipe::AddPlusOnePlusOneCounters(1),
    activation_zone: "Battlefield",
    sorcery_speed_only: true,
    target_spec: "Creature",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

/// The Ooze: "{T}: Exile target card from a graveyard. Create a Mutagen
/// token."
const OOZE: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[AbilityCostRecipe::Tap],
    effect: AbilityEffectRecipe::StandardProgram("crate::popular_w12_v1::ooze_exile"),
    activation_zone: "Battlefield",
    sorcery_speed_only: false,
    target_spec: "CardInGraveyards",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

pub(super) fn activated_ability_recipes_for(name: &str) -> &'static [ActivatedAbilityRecipe] {
    match name {
        "Mutagen Token" => &MUTAGEN,
        "The Ooze" => &OOZE,
        _ => &[],
    }
}

/// Identity tokens for the card-db hash. The triggers themselves are
/// `popular_w12_v1::triggers_for`.
pub(super) fn trigger_recipe_for(name: &str) -> &'static str {
    match name {
        "Bejeweled Warg" => "trample;combat_damage_to_player:choose_one:plus_one_counter_target_controlled_wolf|create_treasure_token",
        "Guiding Hydra" => "enters_with_x_counters;beginning_of_your_combat:may_remove_plus_one_counter_from_source_if_you_do_plus_one_counter_each_other_controlled_creature",
        "Practiced Offense" => "spell:plus_one_counter_each_creature_target_player_controls;target_creature_gains_choice_double_strike_or_lifelink_eot;flashback:1W",
        "Gene Pollinator" => "mana:tap_self_and_another_untapped_controlled_permanent:one_mana_any_color",
        "Michelangelo, Weirdness to 11" => "etb:create_mutagen_token;replacement:plus_one_counters_on_controlled_creature_that_many_plus_one",
        "The Ooze" => "controlled_creature_with_plus_one_counter_leaves:mutagen_token_per_plus_one_counter_lki;activated:tap:exile_target_graveyard_card_create_mutagen_token",
        "Mutagen Token" => "activated:1_tap_sacrifice_self:plus_one_counter_target_creature_sorcery_speed",
        _ => "",
    }
}

pub(super) fn alt_cost_for(_name: &str) -> &'static str {
    "None"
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

pub(super) fn flashback_cost_for(name: &str) -> Option<&'static str> {
    match name {
        "Practiced Offense" => Some("{1}{W}"),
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

/// Gene Pollinator: "{T}, Tap an untapped permanent you control: Add one
/// mana of any color."
pub(super) fn mana_ability_def_for(name: &str) -> &'static str {
    match name {
        "Gene Pollinator" => "Some(ManaAbilityDef { cost: ManaAbilityCostDef::TapSelfAndOtherUntappedControlledPermanentV1, amount: ManaAbilityAmountDef::Fixed(1), controller_damage: 0, max_activations_per_turn: None })",
        _ => "None",
    }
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
