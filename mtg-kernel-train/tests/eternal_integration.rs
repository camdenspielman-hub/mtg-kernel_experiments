//! Consolidated integration tests of the training package; CI runs each module in its own
//! process. The modules stay in mtg-kernel/tests/eternal/ and are declared here by path.

#[path = "../../mtg-kernel/tests/eternal/card_semantics_e1_cube_v1.rs"]
mod card_semantics_e1_cube_v1;
#[path = "../../mtg-kernel/tests/eternal/cube_b_census_v1.rs"]
mod cube_b_census_v1;
#[path = "../../mtg-kernel/tests/eternal/cube_deck_signal_v1.rs"]
mod cube_deck_signal_v1;
#[path = "../../mtg-kernel/tests/eternal/cube_draft_build_v1.rs"]
mod cube_draft_build_v1;
#[path = "../../mtg-kernel/tests/eternal/cube_pod_runner_v1.rs"]
mod cube_pod_runner_v1;
#[path = "../../mtg-kernel/tests/eternal/cube_training_driver_v1.rs"]
mod cube_training_driver_v1;
