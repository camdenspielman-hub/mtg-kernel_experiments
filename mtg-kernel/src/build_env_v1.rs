//! Build provenance, read once in the engine crate.
//!
//! build.rs sets the `MTG_KERNEL_BUILD_*` and `MTG_KERNEL_EFFECTIVE_*` values for this crate only.
//! Code that mtg-kernel-train compiles reads them, the package version and the manifest directory
//! through these constants, so the values stay this crate's and stay tracked by its build. The
//! `CRATE_LOCAL_*` constants are the compiler environment as this crate's compile sees it: the
//! second observation point of the build-flag certification in
//! `model_guided_search_contract_digests_v1`, evaluated here in the engine crate.

pub const GIT_HEAD: &str = env!("MTG_KERNEL_BUILD_GIT_HEAD");
pub const GIT_TREE: &str = env!("MTG_KERNEL_BUILD_GIT_TREE");
pub const GIT_CLEAN: &str = env!("MTG_KERNEL_BUILD_GIT_CLEAN");
pub const TRACKED_TREE_SHA256: &str = env!("MTG_KERNEL_BUILD_TRACKED_TREE_SHA256");
pub const TRACKED_TREE_CONTRACT: &str = env!("MTG_KERNEL_BUILD_TRACKED_TREE_CONTRACT");

pub const EFFECTIVE_RUSTFLAGS: Option<&str> = option_env!("MTG_KERNEL_EFFECTIVE_RUSTFLAGS");
pub const EFFECTIVE_ENCODED_RUSTFLAGS: Option<&str> =
    option_env!("MTG_KERNEL_EFFECTIVE_ENCODED_RUSTFLAGS");
pub const EFFECTIVE_BUILD_RUSTFLAGS: Option<&str> =
    option_env!("MTG_KERNEL_EFFECTIVE_BUILD_RUSTFLAGS");
pub const EFFECTIVE_TARGET_RUSTFLAGS: Option<&str> =
    option_env!("MTG_KERNEL_EFFECTIVE_TARGET_RUSTFLAGS");
pub const EFFECTIVE_BUILD_TARGET: Option<&str> = option_env!("MTG_KERNEL_EFFECTIVE_BUILD_TARGET");
pub const EFFECTIVE_RUSTC_WRAPPER: Option<&str> = option_env!("MTG_KERNEL_EFFECTIVE_RUSTC_WRAPPER");
pub const EFFECTIVE_RUSTC_WORKSPACE_WRAPPER: Option<&str> =
    option_env!("MTG_KERNEL_EFFECTIVE_RUSTC_WORKSPACE_WRAPPER");

pub const PACKAGE_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MANIFEST_DIR: &str = env!("CARGO_MANIFEST_DIR");

pub const CRATE_LOCAL_RUSTFLAGS: Option<&str> = option_env!("RUSTFLAGS");
pub const CRATE_LOCAL_CARGO_ENCODED_RUSTFLAGS: Option<&str> =
    option_env!("CARGO_ENCODED_RUSTFLAGS");
pub const CRATE_LOCAL_CARGO_BUILD_RUSTFLAGS: Option<&str> = option_env!("CARGO_BUILD_RUSTFLAGS");
pub const CRATE_LOCAL_CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS: Option<&str> =
    option_env!("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS");
pub const CRATE_LOCAL_CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS: Option<&str> =
    option_env!("CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS");
pub const CRATE_LOCAL_RUSTC: Option<&str> = option_env!("RUSTC");
pub const CRATE_LOCAL_RUSTC_WRAPPER: Option<&str> = option_env!("RUSTC_WRAPPER");
pub const CRATE_LOCAL_RUSTC_WORKSPACE_WRAPPER: Option<&str> =
    option_env!("RUSTC_WORKSPACE_WRAPPER");
pub const CRATE_LOCAL_CARGO_BUILD_TARGET: Option<&str> = option_env!("CARGO_BUILD_TARGET");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_equal_their_environment_reads() {
        assert_eq!(GIT_HEAD, env!("MTG_KERNEL_BUILD_GIT_HEAD"));
        assert_eq!(GIT_TREE, env!("MTG_KERNEL_BUILD_GIT_TREE"));
        assert_eq!(GIT_CLEAN, env!("MTG_KERNEL_BUILD_GIT_CLEAN"));
        assert_eq!(
            TRACKED_TREE_SHA256,
            env!("MTG_KERNEL_BUILD_TRACKED_TREE_SHA256")
        );
        assert_eq!(
            TRACKED_TREE_CONTRACT,
            env!("MTG_KERNEL_BUILD_TRACKED_TREE_CONTRACT")
        );
        assert_eq!(
            EFFECTIVE_RUSTFLAGS,
            option_env!("MTG_KERNEL_EFFECTIVE_RUSTFLAGS")
        );
        assert_eq!(
            EFFECTIVE_ENCODED_RUSTFLAGS,
            option_env!("MTG_KERNEL_EFFECTIVE_ENCODED_RUSTFLAGS")
        );
        assert_eq!(
            EFFECTIVE_BUILD_RUSTFLAGS,
            option_env!("MTG_KERNEL_EFFECTIVE_BUILD_RUSTFLAGS")
        );
        assert_eq!(
            EFFECTIVE_TARGET_RUSTFLAGS,
            option_env!("MTG_KERNEL_EFFECTIVE_TARGET_RUSTFLAGS")
        );
        assert_eq!(
            EFFECTIVE_BUILD_TARGET,
            option_env!("MTG_KERNEL_EFFECTIVE_BUILD_TARGET")
        );
        assert_eq!(
            EFFECTIVE_RUSTC_WRAPPER,
            option_env!("MTG_KERNEL_EFFECTIVE_RUSTC_WRAPPER")
        );
        assert_eq!(
            EFFECTIVE_RUSTC_WORKSPACE_WRAPPER,
            option_env!("MTG_KERNEL_EFFECTIVE_RUSTC_WORKSPACE_WRAPPER")
        );
        assert_eq!(PACKAGE_VERSION, env!("CARGO_PKG_VERSION"));
        assert_eq!(MANIFEST_DIR, env!("CARGO_MANIFEST_DIR"));
        assert_eq!(CRATE_LOCAL_RUSTFLAGS, option_env!("RUSTFLAGS"));
        assert_eq!(
            CRATE_LOCAL_CARGO_ENCODED_RUSTFLAGS,
            option_env!("CARGO_ENCODED_RUSTFLAGS")
        );
        assert_eq!(
            CRATE_LOCAL_CARGO_BUILD_RUSTFLAGS,
            option_env!("CARGO_BUILD_RUSTFLAGS")
        );
        assert_eq!(
            CRATE_LOCAL_CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS,
            option_env!("CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS")
        );
        assert_eq!(
            CRATE_LOCAL_CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS,
            option_env!("CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS")
        );
        assert_eq!(CRATE_LOCAL_RUSTC, option_env!("RUSTC"));
        assert_eq!(CRATE_LOCAL_RUSTC_WRAPPER, option_env!("RUSTC_WRAPPER"));
        assert_eq!(
            CRATE_LOCAL_RUSTC_WORKSPACE_WRAPPER,
            option_env!("RUSTC_WORKSPACE_WRAPPER")
        );
        assert_eq!(
            CRATE_LOCAL_CARGO_BUILD_TARGET,
            option_env!("CARGO_BUILD_TARGET")
        );
    }
}
