//! Card hooks for the December 2026 Standard top-10 lane w13: Azorius and Boros Momo, and Torch the Tower.
//! Cards: Daydream, Gleaming Bastion, Momo, Friendly Flier, Nurturing Pixie, Springleaf Drum, Starfield Shepherd, Steamcore Scholar, The Naked Time, Torch the Tower, Authority of the Consuls, Sunspine Lynx, Pyrrhic Strike.
//!
//! `build_standard_top10_v1` consults every function here for every card,
//! so each function answers only for this lane's cards and returns its
//! default for every other name. Edit only this lane's cards.
#![allow(dead_code)]

use super::standard_lands::StandardLandFields;
#[allow(unused_imports)]
use super::{AbilityCostRecipe, AbilityEffectRecipe, ActivatedAbilityRecipe, Special};

/// Daydream: "Exile target creature you control, then return that card to
/// the battlefield under its owner's control with a +1/+1 counter on it."
/// Its flashback {2}{W} is `flashback_cost_for`.
///
/// Torch the Tower: "Torch the Tower deals 2 damage to target creature or
/// planeswalker. If this spell was bargained, instead it deals 3 damage to
/// that permanent and you scry 1. If a permanent dealt damage by Torch the
/// Tower would die this turn, exile it instead." Bargain is
/// `optional_additional_cost_for`.
pub(super) fn special_for(name: &str) -> Option<Special> {
    match name {
        "Daydream" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::ControlledCreature",
            program: "crate::popular_w13_v1::daydream",
        }),
        "Torch the Tower" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::CreatureOrPlaneswalker",
            program: "crate::popular_w13_v1::torch_the_tower",
        }),
        _ => None,
    }
}

/// Momo, Friendly Flier, Nurturing Pixie and Starfield Shepherd: "Flying".
/// Steamcore Scholar: "Flying, vigilance".
pub(super) fn keywords_for(name: &str) -> &'static [&'static str] {
    match name {
        "Momo, Friendly Flier" | "Nurturing Pixie" | "Starfield Shepherd" => &["Keywords::FLYING"],
        "Steamcore Scholar" => &["Keywords::FLYING", "Keywords::VIGILANCE"],
        _ => &[],
    }
}

pub(super) fn activated_ability_recipes_for(_name: &str) -> &'static [ActivatedAbilityRecipe] {
    &[]
}

pub(super) fn trigger_recipe_for(name: &str) -> &'static str {
    match name {
        "Daydream" => concat!(
            "spell:exile_target_controlled_creature:",
            "return_that_card_owner_control_with_plus_one_counter;flashback_2W"
        ),
        "Gleaming Bastion" => {
            "mana:c;mana:w_or_u:only_if_entered_this_turn_or_controls_basic_land"
        }
        "Momo, Friendly Flier" => concat!(
            "flying;static:first_non_lemur_flying_creature_spell_you_cast_during_each_of_your_turns:",
            "costs_1_less;another_controlled_flying_creature_enters:source_plus_1_plus_1_until_eot"
        ),
        "Nurturing Pixie" => concat!(
            "flying;etb:return_up_to_one_target_non_faerie_nonland_controlled_permanent_to_owners_hand:",
            "if_returned_plus_one_counter_on_this"
        ),
        "Starfield Shepherd" => concat!(
            "flying;etb:search_basic_plains_or_creature_mv_at_most_1:reveal_to_hand_shuffle;",
            "warp_1W:beginning_next_end_step_exile:cast_from_exile_later_turn"
        ),
        "Springleaf Drum" => "mana:tap_self_and_untapped_controlled_creature:any_color",
        "Steamcore Scholar" => concat!(
            "flying;vigilance;etb:draw_2:",
            "then_discard_2_unless_discard_instant_or_sorcery_or_flying_creature_card"
        ),
        "The Naked Time" => concat!(
            "saga;i:search_basic_mountain_battlefield_tapped_shuffle;",
            "ii:this_turn_controlled_creature_enters:plus_one_counter_and_haste_until_eot;",
            "iii:sacrifice_a_land"
        ),
        "Torch the Tower" => concat!(
            "bargain;spell:2_damage_target_creature_or_planeswalker:",
            "bargained_3_damage_instead_and_scry_1;",
            "permanent_dealt_damage_by_this_would_die_this_turn:exile_instead"
        ),
        _ => "",
    }
}

/// Starfield Shepherd: "Warp {1}{W}" (Haliya's and Mightform Harmonizer's
/// shape: the warp cost is paid from the hand instead of the mana cost).
pub(super) fn alt_cost_for(name: &str) -> &'static str {
    match name {
        "Starfield Shepherd" => "Some(AltCostDef { components: &[CostComponent::Mana(Cost { pips: &[Pip::Colored(ManaColor::W)], generic: 1, x_count: 0 })], condition: AltCostCondition::WarpFromHand })",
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

/// Torch the Tower: "Bargain (You may sacrifice an artifact, enchantment, or
/// token as you cast this spell.)"
pub(super) fn optional_additional_cost_for(name: &str) -> &'static str {
    match name {
        "Torch the Tower" => "Some(OptionalAdditionalCostDef::Bargain)",
        _ => "None",
    }
}

pub(super) fn additional_cost_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn kicker_cost_for(_name: &str) -> Option<&'static str> {
    None
}

/// Daydream: "Flashback {2}{W}".
pub(super) fn flashback_cost_for(name: &str) -> Option<&'static str> {
    (name == "Daydream").then_some("{2}{W}")
}

/// The Naked Time: "I -- Search your library for a basic Mountain card, put
/// it onto the battlefield tapped, then shuffle. II -- Whenever a creature
/// you control enters this turn, put a +1/+1 counter on it and it gains
/// haste until end of turn. III -- Sacrifice a land."
pub(super) fn saga_for(name: &str) -> &'static str {
    match name {
        "The Naked Time" => "Some(SagaDef { chapter_effects: &[crate::popular_w13_v1::naked_time_one, crate::popular_w13_v1::naked_time_two, crate::popular_w13_v1::naked_time_three] })",
        _ => "None",
    }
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

/// Springleaf Drum: "{T}, Tap an untapped creature you control: Add one mana
/// of any color." Saruli Caretaker's cost: the other creature is named as
/// the cost target, and it may be summoning sick (the cost says "tap", not
/// {T}). The Drum is not a creature, so it can pay its own {T} the turn it
/// enters. Its colors are `produces_mana`.
pub(super) fn mana_ability_def_for(name: &str) -> &'static str {
    match name {
        "Springleaf Drum" => "Some(ManaAbilityDef { cost: ManaAbilityCostDef::TapSelfAndOtherUntappedControlledCreature, amount: ManaAbilityAmountDef::Fixed(1), controller_damage: 0, max_activations_per_turn: None })",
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

/// Gleaming Bastion: "{T}: Add {C}." is its primary mana ability.
pub(super) fn primary_mana_ability_colors(name: &str) -> Option<Vec<&'static str>> {
    match name {
        "Gleaming Bastion" => Some(vec!["C"]),
        _ => None,
    }
}

/// Gleaming Bastion: "{T}: Add {W} or {U}. Activate only if this land
/// entered this turn or if you control a basic land." (Hidden Lair's shape;
/// the condition is `land_fields` below.)
pub(super) fn additional_mana_abilities(name: &str) -> Option<String> {
    match name {
        "Gleaming Bastion" => Some("&[AdditionalManaAbilityDef { colors: &[ManaColor::W, ManaColor::U], mana_cost: Cost { pips: &[], generic: 0, x_count: 0 }, ability: ManaAbilityDef { cost: ManaAbilityCostDef::TapSelf, amount: ManaAbilityAmountDef::Fixed(1), controller_damage: 0, max_activations_per_turn: None } }]".to_string()),
        _ => None,
    }
}

pub(super) fn land_fields(name: &str, fields: &mut StandardLandFields) {
    if name == "Gleaming Bastion" {
        fields.additional_mana_ability_conditions =
            "&[Some(ManaAbilityConditionDef::SourceEnteredThisTurnOrControlsBasicLandV1)]".into();
    }
}
