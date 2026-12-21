//! Consolidated integration tests of the training package; CI runs each module in its own
//! process. The modules stay in mtg-kernel/tests/pauper/ and are declared here by path.

#[path = "../../mtg-kernel/tests/pauper/cycle4_m3_audit_cli_v1.rs"]
mod cycle4_m3_audit_cli_v1;
#[path = "../../mtg-kernel/tests/pauper/learned_bo3_configurations_v1.rs"]
mod learned_bo3_configurations_v1;
