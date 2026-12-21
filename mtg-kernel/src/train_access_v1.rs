//! Forwarding wrappers for crate-private items that code compiled by mtg-kernel-train uses and
//! that are defined in files this split does not edit: the heavily pinned engine.rs, rl.rs,
//! rl_session.rs and human_bo3_v1.rs, and the hot files state.rs, reveal_meaning_v3.rs,
//! rl_session/flat_action_v3.rs, rl_session/flat_action_v4.rs and human_bo3_v1/visible.rs, which many
//! digests pin. Plain, non-inline functions, each one forwarding call (or one field borrow); inherent
//! wrappers are named `<name>_ta1` and moved code calls them by that name; pub type aliases cover the
//! rl_session.rs:898-907 re-export group; pub const copies cover the FEATURE_* consts the moved code
//! uses, so data/flat_policy_v*/ stays untouched. mtg-kernel-train reaches the submodules through the
//! facade modules in lib_train.rs (`pub mod engine { pub use mtg_kernel_core::engine::*;
//! pub use mtg_kernel_core::train_access_v1::engine::*; }`), so path call sites in moved code stay
//! as they are.

/// Forwarding fns for engine.rs items (pub(crate) there).
pub mod engine {
    pub fn target_count(spec: crate::card_def::TargetSpec) -> u8 {
        crate::engine::target_count(spec)
    }

    pub fn target_min_count(spec: crate::card_def::TargetSpec) -> u8 {
        crate::engine::target_min_count(spec)
    }

    pub fn spell_form_target_spec(
        def: &crate::card_def::CardDef,
        form: u8,
    ) -> Option<crate::card_def::TargetSpec> {
        crate::engine::spell_form_target_spec(def, form)
    }

    pub fn finalized_cast_method(
        pending: &crate::engine::PendingCast,
        staged_method: crate::state::CastMethodV4,
        def: &crate::card_def::CardDef,
    ) -> crate::state::CastMethodV4 {
        crate::engine::finalized_cast_method(pending, staged_method, def)
    }

    #[cfg_attr(
        not(feature = "experimental-burn-net8-packed-cuda-v1"),
        allow(dead_code)
    )]
    pub fn issue_standing_decision_v1(
        state: &mut crate::state::GameState,
    ) -> Result<crate::engine::Decision, String> {
        crate::engine::issue_standing_decision_v1(state)
    }

    pub fn with_legacy_rollout_spell_copy_v1<T>(run: impl FnOnce() -> T) -> T {
        crate::engine::with_legacy_rollout_spell_copy_v1(run)
    }
}

/// Forwarding fns for rl.rs items (pub(crate) there). rl.rs's private `Result<T>` alias is spelled out.
pub mod rl {
    pub fn parse_strict_json_value(input: &str) -> serde_json::Result<serde_json::Value> {
        crate::rl::parse_strict_json_value(input)
    }

    pub const fn terminal_tuple_is_valid_v1(
        outcome: crate::rl::TerminalOutcomeV1,
        classification: crate::rl::TerminalClassificationV1,
        winner: Option<crate::rl::PlayerSeatV1>,
        reward: [i32; 2],
    ) -> bool {
        crate::rl::terminal_tuple_is_valid_v1(outcome, classification, winner, reward)
    }

    #[allow(clippy::type_complexity)]
    pub fn spellbench_pending_trigger_public_v2(
        state: &crate::state::GameState,
        actor: crate::ids::PlayerId,
    ) -> std::result::Result<
        Option<(String, crate::rl::StackItemPublicV2, u8, u8, usize)>,
        crate::rl::RlContractError,
    > {
        crate::rl::spellbench_pending_trigger_public_v2(state, actor)
    }

    pub fn spellbench_pending_activation_public_v2(
        state: &crate::state::GameState,
        actor: crate::ids::PlayerId,
    ) -> std::result::Result<
        Option<(String, crate::rl::StackItemPublicV2)>,
        crate::rl::RlContractError,
    > {
        crate::rl::spellbench_pending_activation_public_v2(state, actor)
    }
}

/// Forwarding fns and the rl_session.rs:898-907 group. The aliases name the items through rl_session's
/// pub(crate) bindings; the leaf definitions (search_state.rs, key_step.rs, sampler.rs) are pub.
pub mod rl_session {
    pub fn explicit_deck_hash_v1(mainboard: &[u16]) -> u64 {
        crate::rl_session::explicit_deck_hash_v1(mainboard)
    }

    pub fn future_chance_seed_v3(seed: u64) -> u64 {
        crate::rl_session::future_chance_seed_v3(seed)
    }

    pub type PreparedV4SearchRootV1 = crate::rl_session::PreparedV4SearchRootV1;
    pub type SlotFilterV1 = crate::rl_session::SlotFilterV1;
    pub type V4BoundaryEncodingFailureV1 = crate::rl_session::V4BoundaryEncodingFailureV1;
    pub type V4BoundaryScratchV1 = crate::rl_session::V4BoundaryScratchV1;
    pub type V4SearchActionTokenV1 = crate::rl_session::V4SearchActionTokenV1;
    pub type V4SearchSampleMode = crate::rl_session::V4SearchSampleMode;
    pub type V4SearchStateErrorV1 = crate::rl_session::V4SearchStateErrorV1;
}

/// Forwarding fns for human_bo3_v1.rs and human_bo3_v1/visible.rs (pub(crate) there).
pub mod human_bo3_v1 {
    pub fn project_recorded_decision_v1(
        observation: &crate::policy_observation_v6::ObservationV6,
        actions: &[crate::rl::ActionSemanticV1],
        human: crate::rl::PlayerSeatV1,
        prompt_seq: u64,
        selected_engine_index: usize,
    ) -> Result<
        (crate::human_bo3_v1::HumanDecisionV1, u32),
        crate::human_bo3_v1::HumanDecisionErrorV1,
    > {
        crate::human_bo3_v1::project_recorded_decision_v1(
            observation,
            actions,
            human,
            prompt_seq,
            selected_engine_index,
        )
    }

    #[cfg(feature = "gameplay-decision-trace-v1")]
    pub fn gameplay_trace_labels_v1(
        observation: &crate::policy_observation_v6::ObservationV6,
        actions: &[crate::rl::ActionSemanticV1],
    ) -> Result<Vec<String>, crate::human_bo3_v1::HumanDecisionErrorV1> {
        crate::human_bo3_v1::gameplay_trace_labels_v1(observation, actions)
    }
}

/// The FEATURE_* consts the moved non-test code uses (data/flat_policy_v*/ stays untouched).
pub mod native_flat_tensorizer_v3 {
    pub const FEATURE_SCHEMA_VERSION_V3: &str =
        crate::native_flat_tensorizer_v3::FEATURE_SCHEMA_VERSION_V3;
    pub const FEATURE_REGISTRY_VERSION_V3: &str =
        crate::native_flat_tensorizer_v3::FEATURE_REGISTRY_VERSION_V3;
    pub const FEATURE_CONTRACT_DIGEST_V3: &str =
        crate::native_flat_tensorizer_v3::FEATURE_CONTRACT_DIGEST_V3;
    pub const FEATURE_ENCODING_DIGEST_V3: &str =
        crate::native_flat_tensorizer_v3::FEATURE_ENCODING_DIGEST_V3;
    pub const FEATURES_SOURCE_SHA256_V3: &str =
        crate::native_flat_tensorizer_v3::FEATURES_SOURCE_SHA256_V3;
    pub const FEATURE_DESCRIPTOR_SHA256_V3: &str =
        crate::native_flat_tensorizer_v3::FEATURE_DESCRIPTOR_SHA256_V3;
}

pub mod native_flat_tensorizer_v4 {
    pub const FEATURE_SCHEMA_VERSION_V4: &str =
        crate::native_flat_tensorizer_v4::FEATURE_SCHEMA_VERSION_V4;
    pub const FEATURE_REGISTRY_VERSION_V4: &str =
        crate::native_flat_tensorizer_v4::FEATURE_REGISTRY_VERSION_V4;
    pub const FEATURE_CONTRACT_DIGEST_V4: &str =
        crate::native_flat_tensorizer_v4::FEATURE_CONTRACT_DIGEST_V4;
    pub const FEATURE_ENCODING_DIGEST_V4: &str =
        crate::native_flat_tensorizer_v4::FEATURE_ENCODING_DIGEST_V4;
    pub const FEATURES_SOURCE_SHA256_V4: &str =
        crate::native_flat_tensorizer_v4::FEATURES_SOURCE_SHA256_V4;
    pub const FEATURE_DESCRIPTOR_SHA256_V4: &str =
        crate::native_flat_tensorizer_v4::FEATURE_DESCRIPTOR_SHA256_V4;
}

pub mod native_flat_tensorizer_v7 {
    pub const FEATURE_SCHEMA_VERSION_V7: &str =
        crate::native_flat_tensorizer_v7::FEATURE_SCHEMA_VERSION_V7;
    pub const FEATURE_REGISTRY_VERSION_V7: &str =
        crate::native_flat_tensorizer_v7::FEATURE_REGISTRY_VERSION_V7;
    pub const FEATURE_CONTRACT_DIGEST_V7: &str =
        crate::native_flat_tensorizer_v7::FEATURE_CONTRACT_DIGEST_V7;
    pub const FEATURE_ENCODING_DIGEST_V7: &str =
        crate::native_flat_tensorizer_v7::FEATURE_ENCODING_DIGEST_V7;
    pub const FEATURES_SOURCE_SHA256_V7: &str =
        crate::native_flat_tensorizer_v7::FEATURES_SOURCE_SHA256_V7;
    pub const FEATURE_DESCRIPTOR_SHA256_V7: &str =
        crate::native_flat_tensorizer_v7::FEATURE_DESCRIPTOR_SHA256_V7;
}

pub mod native_flat_tensorizer_v8 {
    pub const FEATURE_SCHEMA_VERSION_V8: &str =
        crate::native_flat_tensorizer_v8::FEATURE_SCHEMA_VERSION_V8;
    pub const FEATURE_REGISTRY_VERSION_V8: &str =
        crate::native_flat_tensorizer_v8::FEATURE_REGISTRY_VERSION_V8;
    pub const FEATURE_CONTRACT_DIGEST_V8: &str =
        crate::native_flat_tensorizer_v8::FEATURE_CONTRACT_DIGEST_V8;
    pub const FEATURE_ENCODING_DIGEST_V8: &str =
        crate::native_flat_tensorizer_v8::FEATURE_ENCODING_DIGEST_V8;
    pub const FEATURES_SOURCE_SHA256_V8: &str =
        crate::native_flat_tensorizer_v8::FEATURES_SOURCE_SHA256_V8;
    pub const FEATURE_DESCRIPTOR_SHA256_V8: &str =
        crate::native_flat_tensorizer_v8::FEATURE_DESCRIPTOR_SHA256_V8;
}

pub mod native_flat_tensorizer_v9 {
    pub const FEATURE_SCHEMA_VERSION_V9: &str =
        crate::native_flat_tensorizer_v9::FEATURE_SCHEMA_VERSION_V9;
    pub const FEATURE_REGISTRY_VERSION_V9: &str =
        crate::native_flat_tensorizer_v9::FEATURE_REGISTRY_VERSION_V9;
    pub const FEATURE_CONTRACT_DIGEST_V9: &str =
        crate::native_flat_tensorizer_v9::FEATURE_CONTRACT_DIGEST_V9;
    pub const FEATURE_ENCODING_DIGEST_V9: &str =
        crate::native_flat_tensorizer_v9::FEATURE_ENCODING_DIGEST_V9;
    pub const FEATURES_SOURCE_SHA256_V9: &str =
        crate::native_flat_tensorizer_v9::FEATURES_SOURCE_SHA256_V9;
    pub const FEATURE_DESCRIPTOR_SHA256_V9: &str =
        crate::native_flat_tensorizer_v9::FEATURE_DESCRIPTOR_SHA256_V9;
}

// Renamed inherent wrappers `<name>_ta1` (call sites in moved non-test code are renamed).
impl crate::engine::PendingCast {
    pub fn selected_x_v59_ta1(&self) -> Option<u16> {
        self.selected_x_v59()
    }
}

impl crate::human_bo3_v1::HumanDecisionProjectorV1 {
    pub fn new_v4_ta1(human_seat: crate::rl::PlayerSeatV1) -> Self {
        Self::new_v4(human_seat)
    }
}

impl crate::rl_session::FastActorSessionV1 {
    pub fn import_infoset_with_surface_v1_ta1(
        template: &crate::rl_session::FastActorSessionV1,
        state: crate::state::GameState,
        own_decision_index: u64,
        context: Option<crate::policy_surface_v5::SurfaceContextV1>,
    ) -> crate::rl_session::FastActorSessionV1 {
        Self::import_infoset_with_surface_v1(template, state, own_decision_index, context)
    }

    pub fn diagnostic_remaining_headroom_v1_ta1(&self) -> [u64; 2] {
        self.diagnostic_remaining_headroom_v1()
    }

    #[cfg(feature = "experimental-burn-net8-packed-cuda-v1")]
    pub fn diagnostic_draw_consistent_swap_clone_v1_ta1(
        &self,
        owner: crate::ids::PlayerId,
    ) -> Option<Self> {
        self.diagnostic_draw_consistent_swap_clone_v1(owner)
    }

    #[cfg(any(test, feature = "experimental-burn-net8-packed-cuda-v1"))]
    pub fn diagnostic_certificate_perturbed_clone_v1_ta1(
        &self,
        library: Option<usize>,
        rng: bool,
    ) -> Result<Self, String> {
        self.diagnostic_certificate_perturbed_clone_v1(library, rng)
    }

    pub fn current_offered_hand_cast_ids_v1_ta1(&self) -> Vec<u16> {
        self.current_offered_hand_cast_ids_v1()
    }

    pub fn enable_flat_v9_history_v1_ta1(&mut self) -> Result<(), String> {
        self.enable_flat_v9_history_v1()
    }

    pub fn native_full_trajectory_deck_hashes_v1_ta1(
        &self,
    ) -> crate::rl_session::SessionDeckHashesV1 {
        self.native_full_trajectory_deck_hashes_v1()
    }

    pub fn native_full_trajectory_current_binding_v2_ta1(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
    ) -> Result<
        crate::rl_session::FlatActionDecisionBindingV2,
        crate::rl_session::FlatActionDecisionSliceErrorV1,
    > {
        self.native_full_trajectory_current_binding_v2(expected)
    }

    pub fn enable_spellbench_neutral_choices_ta1(&mut self) {
        self.enable_spellbench_neutral_choices()
    }

    pub fn current_action_source_card_v1_ta1(&self, index: u32) -> Option<u16> {
        self.current_action_source_card_v1(index)
    }

    pub fn current_action_source_cards_v1_ta1(&self) -> Vec<u16> {
        self.current_action_source_cards_v1()
    }

    pub fn kernel_search_state_v1_ta1(&self) -> &crate::state::GameState {
        self.kernel_search_state_v1()
    }

    pub fn kernel_search_v4_root_clone_v3_ta1(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
    ) -> Result<(Self, Vec<u32>), crate::kernel_native_search_opponent_v1::KernelNativeSearchErrorV1>
    {
        self.kernel_search_v4_root_clone_v3(expected)
    }

    pub fn kernel_search_private_diagnostic_identity_v1_ta1(&self) -> &str {
        self.kernel_search_private_diagnostic_identity_v1()
    }

    pub fn kernel_search_redeterminized_clone_v1_ta1(
        &self,
        simulation_seed: u64,
    ) -> Result<
        crate::rl_session::FastActorSessionV1,
        crate::kernel_native_search_opponent_v1::KernelNativeSearchErrorV1,
    > {
        self.kernel_search_redeterminized_clone_v1(simulation_seed)
    }

    pub fn census_redeterminized_clone_v1_ta1(&self, seed: u64) -> Result<Self, String> {
        self.census_redeterminized_clone_v1(seed)
    }

    pub fn census_edited_clone_v1_ta1(
        &self,
        edit: impl FnOnce(&mut crate::state::GameState),
    ) -> Self {
        self.census_edited_clone_v1(edit)
    }

    pub fn infoset_marks_v1_ta1(&self, seat: crate::ids::PlayerId) -> Vec<(usize, usize)> {
        self.infoset_marks_v1(seat)
    }

    // Hot file rl_session/flat_action_v3.rs.
    pub fn into_flat_action_v3_ta1(self) -> Self {
        self.into_flat_action_v3()
    }

    #[cfg(feature = "experimental-burn-net8-packed-cuda-v1")]
    pub fn from_public_terminal_fixture_v1_ta1(state: crate::state::GameState) -> Self {
        Self::from_public_terminal_fixture_v1(state)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn reset_cube_flat_action_v1_ta1(
        episode_id: u64,
        seed: u64,
        max_physical_decisions: u64,
        max_policy_steps: u64,
        deck_ids: crate::rl_session::SessionDeckIdsV1,
        mainboards: [Vec<u16>; 2],
        starting_player: crate::ids::PlayerId,
        windows: [crate::priority_action_windows_v1::SeatPriorityWindowsV1; 2],
        deck_format: Option<crate::sideboard::DeckFormatV1>,
    ) -> Result<Self, crate::rl_session::RlSessionError> {
        Self::reset_cube_flat_action_v1(
            episode_id,
            seed,
            max_physical_decisions,
            max_policy_steps,
            deck_ids,
            mainboards,
            starting_player,
            windows,
            deck_format,
        )
    }

    pub fn human_current_decision_input_v1_ta1(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
        human_seat: crate::rl::PlayerSeatV1,
    ) -> Result<
        (
            crate::policy_observation_v6::ObservationV6,
            Vec<crate::rl::ActionSemanticV1>,
            crate::rl_session::FlatActionDecisionBindingV3,
        ),
        crate::rl_session::FlatActionDecisionSliceErrorV1,
    > {
        self.human_current_decision_input_v1(expected, human_seat)
    }

    // Hot file rl_session/flat_action_v4.rs.
    pub fn diagnostic_current_decision_input_v4_ta1(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
    ) -> Result<
        (
            crate::policy_observation_v6::ObservationV6,
            Vec<crate::rl::ActionSemanticV1>,
        ),
        crate::rl_session::FlatActionDecisionSliceErrorV1,
    > {
        self.diagnostic_current_decision_input_v4(expected)
    }

    pub fn actor_visible_decision_v4_ta1(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
    ) -> Result<
        (
            crate::policy_observation_v6::ObservationV6,
            Vec<crate::rl::ActionSemanticV1>,
        ),
        crate::rl_session::FlatActionDecisionSliceErrorV1,
    > {
        self.actor_visible_decision_v4(expected)
    }

    pub fn human_current_decision_input_v4_ta1(
        &self,
        expected: crate::rl_session::FastActorDecisionV1,
        human_seat: crate::rl::PlayerSeatV1,
    ) -> Result<
        (
            crate::policy_observation_v6::ObservationV6,
            Vec<crate::rl::ActionSemanticV1>,
            crate::rl_session::FlatActionDecisionBindingV3,
        ),
        crate::rl_session::FlatActionDecisionSliceErrorV1,
    > {
        self.human_current_decision_input_v4(expected, human_seat)
    }
}

impl crate::rl_session::RlEpisodeSessionV1 {
    pub fn enable_reveal_meaning_v3_ta1(&mut self) {
        self.enable_reveal_meaning_v3()
    }

    pub fn enable_spellbench_neutral_choices_ta1(&mut self) {
        self.enable_spellbench_neutral_choices()
    }
}

// Hot file rl_session/flat_action_v3.rs: the V2 binding inside FlatActionDecisionBindingV3 (a
// pub(crate) tuple field), by value: both types are Copy.
impl crate::rl_session::FlatActionDecisionBindingV3 {
    pub fn binding_v2_ta1(&self) -> crate::rl_session::FlatActionDecisionBindingV2 {
        self.0
    }
}

// Hot file state.rs: the reveal journal field, by shared reference.
impl crate::state::GameState {
    pub fn reveal_meaning_v3_ta1(&self) -> &crate::reveal_meaning_v3::RevealJournalV3 {
        &self.reveal_meaning_v3
    }
}

// Hot file reveal_meaning_v3.rs. RevealJournalV3 itself is `pub` (a type cannot be wrapped).
impl crate::reveal_meaning_v3::RevealJournalV3 {
    pub fn take_delta_ta1(&self, cursor: &mut [usize; 2]) -> Option<serde_json::Value> {
        self.take_delta(cursor)
    }
}
