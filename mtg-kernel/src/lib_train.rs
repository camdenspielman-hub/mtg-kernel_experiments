//! Library root of the mtg-kernel-train package (lib name `mtg_kernel`, over the engine crate
//! `mtg_kernel_core`, the mtg-kernel package).
//!
//! It re-exports the engine crate and declares the training modules. lib.rs declares the same 125
//! modules under `#[cfg(test)]`, so their unit tests stay in the engine crate's lib-test; here they
//! are `#[cfg(not(test))]`. `crate::` paths in the training modules reach engine items through the
//! glob re-export.
pub use mtg_kernel_core::*;

#[cfg(not(test))]
pub(crate) mod agent_bridge_flat_v4;

#[cfg(not(test))]
pub(crate) mod agent_bridge_flat_v4_encode;

#[cfg(not(test))]
pub mod agent_bridge_v1;

#[cfg(not(test))]
pub mod async_flat_scored_rollout_v1;

#[cfg(not(test))]
pub mod async_flat_scored_rollout_v2;

#[cfg(not(test))]
pub mod bounded_staleness_async_harness_v1;

#[cfg(not(test))]
pub mod bounded_staleness_async_production_v1;

#[cfg(not(test))]
pub mod bounded_staleness_async_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod card_semantics_e1_cube_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod common_model_snapshot_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_b_census_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_deck_signal_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_draft_build_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_human_draft_build_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_learned_seat_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_owner_view_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_pilot_adapter_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_pod_runner_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_read_plan_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_seat_package_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_training_driver_v1;

#[cfg(not(test))]
#[cfg(feature = "eternal-fixtures")]
pub mod cube_worker_liveness_v1;

#[cfg(not(test))]
pub mod durable_move_publication_v2;

#[cfg(not(test))]
pub mod durable_publication_v1;

#[cfg(not(test))]
/// Cube M2 encoder-checked uniform selection (T9 `bytes-v1`, T13 uniform arm).
pub mod encoder_checked_uniform_v1;

#[cfg(not(test))]
pub mod engine_identity_v1;

#[cfg(not(test))]
pub mod ex1_v1;

#[cfg(not(test))]
pub mod expanded_deck_training_v1;

#[cfg(not(test))]
#[cfg(feature = "experimental-burn-net8-packed-cuda-v1")]
mod experimental_burn_net8_packed_v1;

#[cfg(not(test))]
pub mod game_summary_v1;

#[cfg(not(test))]
#[cfg(feature = "gameplay-checkpoint-reconstruction-v1")]
pub mod gameplay_checkpoint_reconstruction_v1;

#[cfg(not(test))]
#[cfg(feature = "gpu-exact-v1")]
pub mod gpu_exact_v1;

#[cfg(not(test))]
pub mod human_match_v1;

#[cfg(not(test))]
pub mod human_match_v2;

#[cfg(not(test))]
pub(crate) mod inference_cache_v1;

#[cfg(not(test))]
pub mod learned_bo3_v1;

#[cfg(not(test))]
pub mod m4_sampler_v1;

#[cfg(not(test))]
pub mod model_guided_search_authority_v1;

#[cfg(not(test))]
pub mod model_guided_search_contract_digests_v1;

#[cfg(not(test))]
pub mod model_guided_search_core_v1;

#[cfg(not(test))]
#[cfg(any(
    test,
    feature = "experimental-burn-net8-packed-cuda-v1",
    feature = "viewer-recording-v1"
))]
pub(crate) mod model_guided_search_core_v4;

#[cfg(not(test))]
pub mod model_guided_search_outcome_v4;

#[cfg(not(test))]
pub mod model_guided_search_prior_quantization_v1;

#[cfg(not(test))]
pub mod model_guided_search_value_quantization_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_baseline_checkpoint_chain_v4;

#[cfg(not(test))]
pub mod native_checkpoint_evaluator_v1;

#[cfg(not(test))]
pub mod native_checkpoint_export_v1;

#[cfg(not(test))]
pub mod native_checkpoint_inference_v1;

#[cfg(not(test))]
pub mod native_checkpoint_runner_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub mod native_checkpoint_shadow_stdio_v1;

#[cfg(not(test))]
pub mod native_cuda_qualification_metrics_v1;

#[cfg(not(test))]
pub mod native_cycle4_arm_v1;

#[cfg(not(test))]
pub mod native_cycle4_m3_audit_v1;

#[cfg(not(test))]
pub mod native_cycle4_routing_v1;

#[cfg(not(test))]
#[cfg(all(
    feature = "native-training-store-v2-production",
    target_os = "windows",
    target_env = "msvc",
    any(target_arch = "x86_64", target_arch = "aarch64"),
    not(debug_assertions)
))]
pub mod native_cycle4_run_record_v1;

#[cfg(not(test))]
pub mod native_expanded_training_run_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_flat_cpu_reference_v1;

#[cfg(not(test))]
#[cfg(feature = "native-flat-tensorizer-diagnostic")]
pub mod native_flat_tensorizer_diagnostic_v1;

#[cfg(not(test))]
pub mod native_flat_tensorizer_v6;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_full_episode_trajectory_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_full_episode_trajectory_v2;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_ladder_opponent_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_ladder_pool_resolution_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_ladder_promotion_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub mod native_opponent_policy_v2;

#[cfg(not(test))]
#[allow(dead_code)]
pub mod native_opponent_sampler_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_policy_anchor_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_policy_baseline_state_v4;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_policy_train_step_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_population_opponent_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub mod native_population_refresh_builder_cycle4_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_population_refresh_manifest_cycle4_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_population_refresh_manifest_v1;

#[cfg(not(test))]
pub mod native_science_loop_v1;

#[cfg(not(test))]
pub mod native_search_collection_v3;

#[cfg(not(test))]
pub mod native_search_trajectory_v3;

#[cfg(not(test))]
#[cfg(all(
    feature = "native-training-store-v2-production",
    target_os = "windows",
    target_env = "msvc",
    any(target_arch = "x86_64", target_arch = "aarch64"),
    not(debug_assertions)
))]
pub mod native_store_production_capture_v2;

#[cfg(not(test))]
mod native_structured_policy_residual_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_train_state_payload_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_trainer_schedule_v2;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_trainer_v1;

#[cfg(not(test))]
pub mod native_training_executor_v1;

#[cfg(not(test))]
pub mod native_training_phase_diagnostic_v1;

#[cfg(not(test))]
pub mod native_training_store_bootstrap_v2;

#[cfg(not(test))]
pub mod native_training_store_boundary_v2;

#[cfg(not(test))]
pub mod native_training_store_checkpoint_v3;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_training_store_checkpoint_v4;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_training_store_digest_v1;

#[cfg(not(test))]
pub mod native_training_store_layout_v2;

#[cfg(not(test))]
pub mod native_training_store_prepared_segment_v2;

#[cfg(not(test))]
pub mod native_training_store_reference_latest_v2;

#[cfg(not(test))]
pub mod native_training_store_resume_v2;

#[cfg(not(test))]
pub mod native_training_store_root_v2;

#[cfg(not(test))]
pub mod native_training_store_run_v2;

#[cfg(not(test))]
pub mod native_training_store_segment_continuation_v2;

#[cfg(not(test))]
pub mod native_training_store_segment_manifest_v2;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_training_store_segment_representability_v2;

#[cfg(not(test))]
pub mod native_training_store_update_group_v1;

#[cfg(not(test))]
#[allow(dead_code)]
pub(crate) mod native_training_store_update_group_v4;

#[cfg(not(test))]
pub mod native_training_store_v2;

#[cfg(not(test))]
pub mod native_tts_s1_corpus_v1;

#[cfg(not(test))]
pub mod native_tts_s1_replay_v1;

#[cfg(not(test))]
pub mod paired_bo1_harness_v1;

#[cfg(not(test))]
pub mod phase1_agent_v1;

#[cfg(not(test))]
pub mod phase1_bo3_collection_v1;

#[cfg(not(test))]
pub mod phase1_bo3_learning_v1;

#[cfg(not(test))]
pub mod phase1_registry_transfer_v1;

#[cfg(not(test))]
pub mod phase1_w8a_live_swap_self_play_v1;

#[cfg(not(test))]
pub(crate) mod private_physical_trajectory_core;

#[cfg(not(test))]
pub(crate) mod private_physical_trajectory_v1;

#[cfg(not(test))]
pub(crate) mod private_physical_trajectory_v2;

#[cfg(not(test))]
pub mod regret_census_v1;

#[cfg(not(test))]
pub mod s_transformer_v1;

#[cfg(not(test))]
#[cfg(feature = "saved-input-scalar-diagnostic")]
pub mod saved_input_scalar_diagnostic;

#[cfg(not(test))]
pub mod sideboard_play_policy_v1;

#[cfg(not(test))]
pub mod sideboard_search_campaign_v1;

#[cfg(not(test))]
pub mod spellbench_qualify_v1;

#[cfg(not(test))]
pub mod spellbench_scorer_v1;

#[cfg(not(test))]
/// Frozen committed-source-tree capture for science workload preflight and
/// postflight binding.
pub mod strict_source_tree_attestation_v1;

#[cfg(not(test))]
pub mod trace;

#[cfg(not(test))]
pub(crate) mod training_math_v1;

#[cfg(not(test))]
#[cfg(feature = "viewer-recording-v1")]
pub mod viewer_capture_v1;

#[cfg(not(test))]
pub mod w5_xact_v1;

#[cfg(not(test))]
pub mod win_search_v1;

#[cfg(not(test))]
pub mod xmage_observed_inference_v1;

#[cfg(not(test))]
#[cfg(feature = "experimental-burn-net8-packed-cuda-v1")]
pub use experimental_burn_net8_packed_v1::run_public_entropy_gradient_probe_v1;
/// Runs the opt-in production-parameter Burn/CUDA diagnostic. This surface is
/// intentionally hidden from normal documentation and absent from normal
/// builds; it is not a production trainer backend contract.
#[cfg(not(test))]
#[cfg(feature = "experimental-burn-net8-packed-cuda-v1")]
#[doc(hidden)]
pub fn run_experimental_burn_net8_packed_cuda_v1() -> Result<(), Box<dyn std::error::Error>> {
    experimental_burn_net8_packed_v1::run_cuda_v1()
}
/// Runs the opt-in Burn/CUDA training-feasibility diagnostic. This is an
/// experimental gradient/optimizer mapping probe, not a production trainer.
#[cfg(not(test))]
#[cfg(feature = "experimental-burn-net8-packed-cuda-v1")]
#[doc(hidden)]
pub fn run_experimental_burn_net8_cuda_train_v1() -> Result<(), Box<dyn std::error::Error>> {
    experimental_burn_net8_packed_v1::run_cuda_training_v1()
}

// Facade modules: each shadows the glob's module of the same name and adds the train_access_v1
// wrappers for that module's crate-private items. A glob never imports another crate's pub(crate)
// names, so the two globs cannot clash, and path call sites in the training modules stay as they
// are.
pub mod engine {
    pub use mtg_kernel_core::engine::*;
    pub use mtg_kernel_core::train_access_v1::engine::*;
}
pub mod rl {
    pub use mtg_kernel_core::rl::*;
    pub use mtg_kernel_core::train_access_v1::rl::*;
}
pub mod rl_session {
    pub use mtg_kernel_core::rl_session::*;
    pub use mtg_kernel_core::train_access_v1::rl_session::*;
}
pub mod human_bo3_v1 {
    pub use mtg_kernel_core::human_bo3_v1::*;
    pub use mtg_kernel_core::train_access_v1::human_bo3_v1::*;
}
pub mod native_flat_tensorizer_v3 {
    pub use mtg_kernel_core::native_flat_tensorizer_v3::*;
    pub use mtg_kernel_core::train_access_v1::native_flat_tensorizer_v3::*;
}
pub mod native_flat_tensorizer_v4 {
    pub use mtg_kernel_core::native_flat_tensorizer_v4::*;
    pub use mtg_kernel_core::train_access_v1::native_flat_tensorizer_v4::*;
}
pub mod native_flat_tensorizer_v7 {
    pub use mtg_kernel_core::native_flat_tensorizer_v7::*;
    pub use mtg_kernel_core::train_access_v1::native_flat_tensorizer_v7::*;
}
pub mod native_flat_tensorizer_v8 {
    pub use mtg_kernel_core::native_flat_tensorizer_v8::*;
    pub use mtg_kernel_core::train_access_v1::native_flat_tensorizer_v8::*;
}
pub mod native_flat_tensorizer_v9 {
    pub use mtg_kernel_core::native_flat_tensorizer_v9::*;
    pub use mtg_kernel_core::train_access_v1::native_flat_tensorizer_v9::*;
}
