//! Card hooks for the December 2026 Standard top-10 lane w15: Dimir Control and 4c Control.
//! Cards: Break Under Pressure, Feed the Cycle, Georgiou, Terran Emperor, Ni'Var Science Academy, Nowhere to Run, Pit of Offerings, Terminal Criticism, M.O.D.O.K..
//!
//! `build_standard_top10_v1` consults every function here for every card,
//! so each function answers only for this lane's cards and returns its
//! default for every other name. Edit only this lane's cards.
#![allow(dead_code)]

use super::standard_lands::StandardLandFields;
#[allow(unused_imports)]
use super::{AbilityCostRecipe, AbilityEffectRecipe, ActivatedAbilityRecipe, Special};

pub(super) fn special_for(name: &str) -> Option<Special> {
    match name {
        "Break Under Pressure" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::TargetOpponent",
            program: "crate::popular_w15_v1::break_under_pressure",
        }),
        // Mode 0 of three: one mode per additional cost
        // (`eternal_cost_choice_v1`); every mode has this target and program.
        "Feed the Cycle" => Some(Special::StandardProgram {
            target_spec: "TargetSpec::CreatureOrPlaneswalker",
            program: "crate::popular_w15_v1::feed_the_cycle",
        }),
        _ => None,
    }
}

pub(super) fn keywords_for(name: &str) -> &'static [&'static str] {
    match name {
        "Nowhere to Run" => &["Keywords::FLASH"],
        _ => &[],
    }
}

pub(super) fn activated_ability_recipes_for(_name: &str) -> &'static [ActivatedAbilityRecipe] {
    &[]
}

pub(super) fn trigger_recipe_for(name: &str) -> &'static str {
    match name {
        "Break Under Pressure" => concat!(
            "spell:target_opponent_sacrifices_greatest_mv_creature_or_planeswalker;",
            "spell:gain_2"
        ),
        "Ni'Var Science Academy" => concat!(
            "enters_tapped_unless_two_other_lands;",
            "enters_untapped:choose_one:target_creature_flying_eot|surveil_1;",
            "mana:u"
        ),
        "Pit of Offerings" => concat!(
            "enters_tapped;",
            "etb:exile_up_to_3_target_graveyard_cards_linked;",
            "mana:c;mana:one_of_linked_exiled_card_colors"
        ),
        "Feed the Cycle" => concat!(
            "additional_cost_choice:forage_exile_3_from_graveyard|forage_sacrifice_food|pay_b;",
            "spell:destroy_target_creature_or_planeswalker"
        ),
        "Nowhere to Run" => concat!(
            "flash;",
            "etb:target_opponent_creature_minus_3_minus_3_eot;",
            "static:opponents_creatures_targetable_as_though_no_hexproof;",
            "static:opponents_creatures_ward_doesnt_trigger"
        ),
        "Georgiou, Terran Emperor" => concat!(
            "static:controller_doesnt_lose_for_0_or_less_life;",
            "controller_end_step:lose_3_draw_1_then_if_life_at_most_0_create_10_officer_tokens"
        ),
        _ => "",
    }
}

pub(super) fn alt_cost_for(_name: &str) -> &'static str {
    "None"
}

pub(super) fn mode2_for(name: &str) -> &'static str {
    match name {
        // Feed the Cycle's second additional cost (sacrifice a Food).
        "Feed the Cycle" => concat!(
            "Some(ModeDef { target_spec: TargetSpec::CreatureOrPlaneswalker, ",
            "effect: crate::popular_w15_v1::feed_the_cycle })"
        ),
        _ => "None",
    }
}

pub(super) fn mode3_for(name: &str) -> &'static str {
    match name {
        // Feed the Cycle's third additional cost (pay {B}).
        "Feed the Cycle" => concat!(
            "Some(ModeDef { target_spec: TargetSpec::CreatureOrPlaneswalker, ",
            "effect: crate::popular_w15_v1::feed_the_cycle })"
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

const PIT_COLORS: [&str; 5] = ["W", "U", "B", "R", "G"];

pub(super) fn primary_mana_ability_colors(name: &str) -> Option<Vec<&'static str>> {
    match name {
        // "{T}: Add {C}." The colored ability is gated per color below.
        "Pit of Offerings" => Some(vec!["C"]),
        _ => None,
    }
}

pub(super) fn additional_mana_abilities(name: &str) -> Option<String> {
    match name {
        // "{T}: Add one mana of any of the exiled cards' colors." One
        // ability per color, each gated by a linked exiled card of it.
        "Pit of Offerings" => Some(format!(
            "&[{}]",
            PIT_COLORS
                .map(|color| format!(
                    "AdditionalManaAbilityDef {{ colors: &[ManaColor::{color}], mana_cost: Cost {{ pips: &[], generic: 0, x_count: 0 }}, ability: ManaAbilityDef {{ cost: ManaAbilityCostDef::TapSelf, amount: ManaAbilityAmountDef::Fixed(1), controller_damage: 0, max_activations_per_turn: None }} }}"
                ))
                .join(", ")
        )),
        _ => None,
    }
}

pub(super) fn land_fields(name: &str, fields: &mut StandardLandFields) {
    match name {
        // "This land enters tapped unless you control two or more other
        // lands."
        "Ni'Var Science Academy" => {
            fields.enters_tapped_unless_controller =
                "Some(EntersTappedUnlessControllerDef::ControlsAtLeastOtherLands(2))".into();
        }
        "Pit of Offerings" => {
            fields.additional_mana_ability_conditions = format!(
                "&[{}]",
                PIT_COLORS
                    .map(|color| format!(
                        "Some(ManaAbilityConditionDef::ExiledWithSourceHasColorV1(ManaColor::{color}))"
                    ))
                    .join(", ")
            );
        }
        _ => {}
    }
}
