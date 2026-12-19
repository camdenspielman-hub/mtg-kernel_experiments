//! The build script's dirty-witness selection (`build_support/git_witness_v1.rs`,
//! included by `build.rs`): which `git status --porcelain=v1 -z` record it
//! watches instead of every tracked path, and when it keeps the full watch.
//! The last tests run the same selection on the status of real Git
//! repositories in a temporary directory.

#[path = "../../build_support/git_witness_v1.rs"]
mod git_witness_v1;

use std::path::{Path, PathBuf};
use std::process::Command;

use git_witness_v1::{
    select_git_witness_v1, untracked_witness_rule_files_v1, worktree_watch_v1, GitWitnessV1,
    WorktreeWatchV1, WITNESS_GIT_PATHS_V1,
};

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

#[test]
fn the_watch_follows_the_witness_and_its_rule_files() {
    let all = WorktreeWatchV1::AllTracked;
    assert_eq!(worktree_watch_v1(b"", false, exists, exists), all);
    assert_eq!(worktree_watch_v1(b" D a.rs\0", false, exists, exists), all);
    assert_eq!(
        worktree_watch_v1(b" M a.rs\0", false, exists, exists),
        WorktreeWatchV1::Witness(vec!["a.rs".to_owned()])
    );
    // The Windows production-store build keeps the full watch on a dirty tree.
    assert_eq!(worktree_watch_v1(b" M a.rs\0", true, exists, exists), all);
    // Only the rule files that exist are watched (Cargo reruns on every build
    // for a missing path), root first, then the witness.
    let only = |names: &'static [&'static str]| move |path: &str| names.contains(&path);
    assert_eq!(
        worktree_watch_v1(
            b"?? d/e/new.txt\0",
            false,
            exists,
            only(&["d/.gitignore", ".gitattributes"])
        ),
        WorktreeWatchV1::Witness(vec![
            ".gitattributes".to_owned(),
            "d/.gitignore".to_owned(),
            "d/e/new.txt".to_owned(),
        ])
    );
    // The Git metadata a witness watch adds: never the config every worktree
    // shares.
    assert_eq!(WITNESS_GIT_PATHS_V1, ["info/exclude", "info/attributes"]);
}

/// A scratch Git repository, removed on drop. Global and system Git
/// configuration (and so a global excludes file) are kept out.
struct ScratchRepo {
    base: PathBuf,
    root: PathBuf,
}

impl ScratchRepo {
    fn new(name: &str) -> Self {
        let base = std::env::temp_dir().join(format!(
            "mtg-kernel-build-witness-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("repo");
        std::fs::create_dir_all(&root).unwrap();
        let repo = Self { base, root };
        repo.git(&["init", "-q"]);
        repo.write(".gitignore", "*.log\n");
        repo.write("a.txt", "a\n");
        repo.write("docs/b.md", "b\n");
        repo.write("sub/.gitignore", "*.tmp\n");
        repo.write("sub/dir/c.rs", "c\n");
        repo.git(&["add", "-A"]);
        repo.git(&["commit", "-q", "-m", "base"]);
        repo
    }

    fn git(&self, args: &[&str]) -> Vec<u8> {
        let output = Command::new("git")
            .arg("-C")
            .arg(&self.root)
            .args([
                "-c",
                "user.name=build-witness-test",
                "-c",
                "user.email=build-witness-test@invalid",
                "-c",
                "commit.gpgSign=false",
                "-c",
                "core.autocrlf=false",
                "-c",
                "init.defaultBranch=main",
            ])
            .args(args)
            .env("HOME", &self.base)
            .env("XDG_CONFIG_HOME", &self.base)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .expect("git must be installed: the build script runs it too");
        assert!(output.status.success(), "git {args:?}: {output:?}");
        output.stdout
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// The watch exactly as `build.rs` computes it for this worktree.
    fn watch(&self, full_watch_required: bool) -> WorktreeWatchV1 {
        let status = self.git(&[
            "--no-optional-locks",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
        ]);
        let root: &Path = &self.root;
        worktree_watch_v1(
            &status,
            full_watch_required,
            |path| {
                std::fs::symlink_metadata(root.join(path))
                    .map(|metadata| metadata.file_type().is_file())
                    .unwrap_or(false)
            },
            |path| root.join(path).exists(),
        )
    }

    fn reset(&self) {
        self.git(&["reset", "-q", "--hard"]);
        self.git(&["clean", "-q", "-f", "-d", "-x"]);
        assert_eq!(self.watch(false), WorktreeWatchV1::AllTracked);
    }
}

impl Drop for ScratchRepo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

fn witness(paths: &[&str]) -> WorktreeWatchV1 {
    WorktreeWatchV1::Witness(paths.iter().map(|path| (*path).to_owned()).collect())
}

#[test]
fn real_git_status_gives_the_expected_watch() {
    let repo = ScratchRepo::new("watch");
    // Clean tree: every tracked path.
    assert_eq!(repo.watch(false), WorktreeWatchV1::AllTracked);

    // A tracked edit, unstaged and staged: that file alone.
    repo.write("docs/b.md", "b2\n");
    assert_eq!(repo.watch(false), witness(&["docs/b.md"]));
    repo.git(&["add", "docs/b.md"]);
    assert_eq!(repo.watch(false), witness(&["docs/b.md"]));
    // The Windows production-store build keeps the full watch.
    assert_eq!(repo.watch(true), WorktreeWatchV1::AllTracked);
    repo.reset();

    // Untracked files only: the first one, after the existing rule files on
    // its directory chain. An ignored file is not a record.
    repo.write("sub/dir/new.txt", "n\n");
    repo.write("sub/dir/z.tmp", "ignored\n");
    repo.write("x.log", "ignored\n");
    assert_eq!(
        repo.watch(false),
        witness(&[".gitignore", "sub/.gitignore", "sub/dir/new.txt"])
    );
    // A tracked edit is preferred over the untracked file.
    repo.write("sub/dir/c.rs", "c2\n");
    assert_eq!(repo.watch(false), witness(&["sub/dir/c.rs"]));
    repo.reset();

    // Only a deletion, or only a rename: no record qualifies, full watch.
    std::fs::remove_file(repo.root.join("a.txt")).unwrap();
    assert_eq!(repo.watch(false), WorktreeWatchV1::AllTracked);
    repo.reset();
    repo.git(&["mv", "a.txt", "renamed.txt"]);
    assert_eq!(repo.watch(false), WorktreeWatchV1::AllTracked);
    // A rename next to an edit: the edit.
    repo.write("docs/b.md", "b3\n");
    assert_eq!(repo.watch(false), witness(&["docs/b.md"]));
    repo.reset();
}
