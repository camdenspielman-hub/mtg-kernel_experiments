//! Card hooks for the December 2026 Standard top-10 lane w14: Jund Sacrifice.
//! Cards: Biotech Specialist, Greedy Freebooter, Lively Dirge, Obsessive Pursuit, Q, Stacking the Deck, Smaug the Magnificent, The Sackville-Bagginses, Umbral Collar Zealot, Witherbloom Charm, Chandra, Spark Hunter, Wolverine, Fierce Fighter, Test of Courage, Lander Token, Vehicle Token.
//!
//! `build_standard_top10_v1` consults every function here for every card,
//! so each function answers only for this lane's cards and returns its
//! default for every other name. Edit only this lane's cards.
#![allow(dead_code)]

use super::standard_lands::StandardLandFields;
#[allow(unused_imports)]
use super::{
    AbilityCostRecipe, AbilityEffectRecipe, ActivatedAbilityRecipe, LibrarySearchFilterRecipe,
    PermanentFilterRecipe, Special,
};

/// Witherbloom Charm's first mode is its printed spell program; the other
/// two are `mode2_for` and `mode3_for`. Lively Dirge (Spree) is modeled as
/// one printed mode per legal mode set: the search alone here, the return
/// alone in `mode2_for`, both in `mode3_for`. Each set's `+{N}` surcharge is
/// `popular_w14_v1::spree_generic`.
pub(super) fn special_for(name: &str) -> Option<Special> {
    match name {
        "Witherbloom Charm" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::None",
            program: "crate::popular_w14_v1::witherbloom_sacrifice",
        }),
        "Lively Dirge" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::None",
            program: "crate::popular_w14_v1::dirge_search",
        }),
        _ => None,
    }
}

pub(super) fn keywords_for(name: &str) -> &'static [&'static str] {
    match name {
        "Smaug the Magnificent" => &["Keywords::FLYING", "Keywords::HASTE"],
        _ => &[],
    }
}

/// Umbral Collar Zealot: "Sacrifice another creature or artifact: Surveil 1."
const UMBRAL_COLLAR_ZEALOT: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[AbilityCostRecipe::SacrificeControlled {
        count: 1,
        filter: PermanentFilterRecipe::AnotherArtifactOrCreature,
    }],
    effect: AbilityEffectRecipe::Surveil(1),
    activation_zone: "Battlefield",
    sorcery_speed_only: false,
    target_spec: "None",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

/// Chandra, Spark Hunter's token: "a 3/2 colorless Vehicle artifact token
/// with crew 1" (Smuggler's Copter's crew ability).
const VEHICLE_TOKEN: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[AbilityCostRecipe::Crew(1)],
    effect: AbilityEffectRecipe::StandardProgram("crate::standard_cards_v1::crew_animation"),
    activation_zone: "Battlefield",
    sorcery_speed_only: false,
    target_spec: "None",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

/// Biotech Specialist's Lander token: "{2}, {T}, Sacrifice this token:
/// Search your library for a basic land card, put it onto the battlefield
/// tapped, then shuffle." (Evolving Wilds' search, with a mana cost.)
const LANDER_TOKEN: [ActivatedAbilityRecipe; 1] = [ActivatedAbilityRecipe {
    cost: &[
        AbilityCostRecipe::Mana {
            colored: None,
            generic: 2,
        },
        AbilityCostRecipe::Tap,
        AbilityCostRecipe::SacrificeSelf,
    ],
    effect: AbilityEffectRecipe::SearchLibraryToBattlefieldTapped {
        filter: LibrarySearchFilterRecipe::BasicLand,
    },
    activation_zone: "Battlefield",
    sorcery_speed_only: false,
    target_spec: "None",
    activation_target_filter: "TargetSpecOnly",
    max_activations_per_turn: None,
}];

pub(super) fn activated_ability_recipes_for(name: &str) -> &'static [ActivatedAbilityRecipe] {
    match name {
        "Umbral Collar Zealot" => &UMBRAL_COLLAR_ZEALOT,
        "Vehicle Token" => &VEHICLE_TOKEN,
        "Lander Token" => &LANDER_TOKEN,
        _ => &[],
    }
}

/// Identity tokens for the card-db hash. The triggers themselves are
/// `popular_w14_v1::triggers_for`.
pub(super) fn trigger_recipe_for(name: &str) -> &'static str {
    match name {
        "Greedy Freebooter" => "dies:scry_1:create_treasure_token",
        "Umbral Collar Zealot" => "activated:sacrifice_another_creature_or_artifact:surveil_1",
        "Smaug the Magnificent" => "flying;haste;attacks:damage_any_target_equal_to_controlled_treasures;your_upkeep:create_treasure_token",
        "Witherbloom Charm" => "spell:choose_one:may_sacrifice_a_permanent_if_you_do_draw_2|gain_5|destroy_nonland_permanent_mv_le_2",
        "Vehicle Token" => "crew:1",
        "Lander Token" => "activated:2_tap_sacrifice_self:search_basic_land_battlefield_tapped_shuffle",
        "Biotech Specialist" => "etb:create_lander_token;you_sacrifice_artifact_lki:damage_2_target_opponent",
        "The Sackville-Bagginses" => "etb:may_sacrifice_another_creature_or_artifact_if_you_do_draw_1_create_treasure;you_sacrifice_token_lki:target_opponent_loses_1",
        "Obsessive Pursuit" => "etb_and_your_upkeep:lose_1_create_clue;you_attack:x_plus_one_counters_target_attacking_x_permanents_you_sacrificed_this_turn_lifelink_if_x_ge_3",
        "Lively Dirge" => "spell:spree:plus_1_search_card_to_graveyard_shuffle|plus_2_return_up_to_two_creature_cards_total_mv_le_4_own_graveyard_to_battlefield|plus_3_both",
        "Q, Stacking the Deck" => "etb:shuffle_exile_until_nonland_grants_exile_hand_card_copy_may_cast_paid_your_turn_while_exiled",
        _ => "",
    }
}

pub(super) fn alt_cost_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn mode2_for(name: &str) -> &'static str {
    match name {
        "Witherbloom Charm" => concat!(
            "Some(ModeDef { target_spec: TargetSpec::None, ",
            "effect: crate::popular_w14_v1::witherbloom_gain })"
        ),
        "Lively Dirge" => concat!(
            "Some(ModeDef { target_spec: TargetSpec::None, ",
            "effect: crate::popular_w14_v1::dirge_return })"
        ),
        _ => "None",
    }
}

pub(super) fn mode3_for(name: &str) -> &'static str {
    match name {
        "Witherbloom Charm" => concat!(
            "Some(ModeDef { target_spec: TargetSpec::StandardV1(",
            "crate::standard_cards_v1::StandardTargetV1::NonlandPermanentManaValueAtMostV1(2)), ",
            "effect: crate::popular_w14_v1::witherbloom_destroy })"
        ),
        "Lively Dirge" => concat!(
            "Some(ModeDef { target_spec: TargetSpec::None, ",
            "effect: crate::popular_w14_v1::dirge_both })"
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
