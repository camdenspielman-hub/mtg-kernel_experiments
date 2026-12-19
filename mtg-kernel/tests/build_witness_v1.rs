//! The build script's dirty-witness selection (`build_support/git_witness_v1.rs`,
//! included by `build.rs`): which `git status --porcelain=v1 -z` record it
//! watches instead of every tracked path, and when it keeps the full watch.

#[path = "../../build_support/git_witness_v1.rs"]
mod git_witness_v1;

use git_witness_v1::{select_git_witness_v1, untracked_witness_rule_files_v1, GitWitnessV1};

/// Every path exists as a regular file except the ones named `missing*`.
fn exists(path: &str) -> bool {
    !path.rsplit('/').next().unwrap().starts_with("missing")
}

fn tracked(path: &str) -> Option<GitWitnessV1> {
    Some(GitWitnessV1 {
        path: path.to_owned(),
        untracked: false,
    })
}

#[test]
fn a_worktree_modification_is_picked() {
    let status = b" M docs/CI-SCOPES.md\0";
    assert_eq!(
        select_git_witness_v1(status, exists),
        tracked("docs/CI-SCOPES.md")
    );
}

#[test]
fn staged_and_staged_plus_worktree_modifications_are_picked() {
    assert_eq!(select_git_witness_v1(b"M  a.rs\0", exists), tracked("a.rs"));
    assert_eq!(select_git_witness_v1(b"MM b.rs\0", exists), tracked("b.rs"));
    assert_eq!(
        select_git_witness_v1(b"A  new.rs\0", exists),
        tracked("new.rs")
    );
}

#[test]
fn the_first_qualifying_record_is_picked() {
    let status = b" M a.rs\0 M b.rs\0";
    assert_eq!(select_git_witness_v1(status, exists), tracked("a.rs"));
}

#[test]
fn a_tracked_record_is_preferred_over_an_untracked_one() {
    let status = b"?? aaa/untracked.txt\0 M zzz/tracked.rs\0";
    assert_eq!(
        select_git_witness_v1(status, exists),
        tracked("zzz/tracked.rs")
    );
}

#[test]
fn an_untracked_record_is_used_only_without_a_tracked_one() {
    let status = b" D gone.rs\0?? dir/sub/new.txt\0";
    assert_eq!(
        select_git_witness_v1(status, exists),
        Some(GitWitnessV1 {
            path: "dir/sub/new.txt".to_owned(),
            untracked: true,
        })
    );
    assert_eq!(
        untracked_witness_rule_files_v1("dir/sub/new.txt"),
        [
            ".gitignore",
            ".gitattributes",
            "dir/.gitignore",
            "dir/.gitattributes",
            "dir/sub/.gitignore",
            "dir/sub/.gitattributes",
        ]
    );
    assert_eq!(
        untracked_witness_rule_files_v1("top.txt"),
        [".gitignore", ".gitattributes"]
    );
}

#[test]
fn renames_and_copies_are_skipped_with_their_source_field() {
    // The source path of a rename or copy is its own NUL-terminated field;
    // it must not be read as a record.
    let status = b"R  new.rs\0old.rs\0C  copy.rs\0orig.rs\0 M after.rs\0";
    assert_eq!(select_git_witness_v1(status, exists), tracked("after.rs"));
    assert_eq!(select_git_witness_v1(b"R  new.rs\0old.rs\0", exists), None);
    assert_eq!(select_git_witness_v1(b" R new.rs\0old.rs\0", exists), None);
}

#[test]
fn a_path_that_is_not_a_regular_file_is_skipped() {
    let status = b" M dir/missing.rs\0 T missing_link\0 M present.rs\0";
    assert_eq!(select_git_witness_v1(status, exists), tracked("present.rs"));
    assert_eq!(select_git_witness_v1(b" M missing.rs\0", exists), None);
}

#[test]
fn a_path_with_a_newline_or_other_unwatchable_bytes_is_skipped() {
    let status = b" M bad\nname.rs\0 M  lead.rs\0 M trail.rs \0 M \xff.rs\0 M ok.rs\0";
    assert_eq!(select_git_witness_v1(status, exists), tracked("ok.rs"));
    assert_eq!(select_git_witness_v1(b" M bad\nname.rs\0", exists), None);
}

#[test]
fn only_deletions_keep_the_full_watch() {
    assert_eq!(select_git_witness_v1(b" D a.rs\0", exists), None);
    assert_eq!(select_git_witness_v1(b" D a.rs\0D  b.rs\0", exists), None);
    // A deleted path never qualifies, even when a file of that name exists.
    assert_eq!(select_git_witness_v1(b" D a.rs\0", |_| true), None);
    assert_eq!(select_git_witness_v1(b"AD a.rs\0UD b.rs\0", |_| true), None);
}

#[test]
fn an_empty_status_keeps_the_full_watch() {
    assert_eq!(select_git_witness_v1(b"", exists), None);
}

#[test]
fn ignored_records_never_qualify() {
    assert_eq!(select_git_witness_v1(b"!! target/x\0", exists), None);
}

#[test]
fn malformed_status_keeps_the_full_watch() {
    // Missing terminator, short record, missing separator, rename without
    // its source field.
    for status in [
        &b" M a.rs"[..],
        b"M\0",
        b" Ma.rs\0",
        b"R  new.rs\0",
        b" M a.rs\0\0",
    ] {
        assert_eq!(select_git_witness_v1(status, exists), None, "{status:?}");
    }
}
