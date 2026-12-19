//! Dirty-witness selection for the build script's commit-tree binding.
//!
//! The only worktree-dependent value the build script exports is
//! `MTG_KERNEL_BUILD_GIT_CLEAN`, the emptiness of
//! `git status --porcelain=v1 --untracked-files=all`. On a clean tree the
//! script watches every tracked path, so any tracked edit makes it dirty
//! again. On a dirty tree that value can only become true again when every
//! status record disappears, including the first one, so watching one dirty
//! path (the witness), the Git metadata and the ignore rules is enough. Any
//! other change leaves the tree dirty and the exported value unchanged, so it
//! need not rerun the script (and rebuild the crate).
//!
//! The selection here is a pure function over `git status --porcelain=v1 -z`
//! output and two file-system probes ([`worktree_watch_v1`]); the build script
//! only prints what it returns. `mtg-kernel/build.rs` and
//! `mtg-kernel/tests/build_witness_v1.rs` both include this file with
//! `#[path]`; the test also runs it on the status of real Git repositories.

/// The dirty path the build script watches in place of every tracked path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitWitnessV1 {
    /// Repository-relative path, exactly as `git status` printed it.
    pub path: String,
    /// True for an untracked (`??`) record. Such a record can also vanish
    /// when an ignore rule starts to cover it, so the caller watches the
    /// `.gitignore` files on its directory chain as well.
    pub untracked: bool,
}

/// One `git status --porcelain=v1 -z` record: two status letters and a path.
struct StatusRecordV1<'a> {
    index: u8,
    worktree: u8,
    path: &'a [u8],
}

/// Splits porcelain v1 `-z` output into records. A rename or copy record is
/// followed by a second NUL-terminated field (its source path), which belongs
/// to that record. Returns `None` for output this parser does not recognize.
fn parse_status_v1(status: &[u8]) -> Option<Vec<StatusRecordV1<'_>>> {
    let mut fields = status.split(|byte| *byte == 0);
    let mut records = Vec::new();
    while let Some(field) = fields.next() {
        if field.is_empty() {
            // Only the terminator of the last record may be empty.
            return fields.next().is_none().then_some(records);
        }
        if field.len() < 4 || field[2] != b' ' {
            return None;
        }
        let (index, worktree) = (field[0], field[1]);
        if matches!(index, b'R' | b'C') || matches!(worktree, b'R' | b'C') {
            // The source path of a rename or copy is the next field.
            fields.next()?;
        }
        records.push(StatusRecordV1 {
            index,
            worktree,
            path: &field[3..],
        });
    }
    // The last record was not NUL-terminated: malformed output.
    None
}

/// A path Cargo can watch exactly: UTF-8, no control characters (a newline
/// would end the `cargo:` directive) and no leading or trailing whitespace.
fn watchable_path_v1(path: &[u8]) -> Option<&str> {
    let path = std::str::from_utf8(path).ok()?;
    if path.is_empty()
        || path.chars().any(char::is_control)
        || path.trim() != path
        || path.starts_with('/')
    {
        return None;
    }
    Some(path)
}

/// Picks the witness from `git status --porcelain=v1 -z` output.
///
/// The witness is the first record that is not a rename, copy or deletion,
/// names a path that `is_regular_file` accepts and has a watchable path.
/// Tracked records (`' M'`, `'M '`, `'MM'`, `'A '`, ...) are preferred; an
/// untracked (`??`) record is used only when no tracked record qualifies.
/// Ignored (`!!`) records never qualify. A deleted path is skipped even if a
/// file of that name has since appeared (Cargo also reruns on every build for
/// a watched path that is missing).
///
/// `None` means the caller keeps the full tracked-path watch: the status is
/// empty (the tree is clean), unrecognized, or has no qualifying record.
pub fn select_git_witness_v1(
    status: &[u8],
    is_regular_file: impl Fn(&str) -> bool,
) -> Option<GitWitnessV1> {
    let records = parse_status_v1(status)?;
    let qualifies = |record: &StatusRecordV1<'_>| -> Option<String> {
        let skipped = |status: u8| matches!(status, b'R' | b'C' | b'D');
        if skipped(record.index) || skipped(record.worktree) {
            return None;
        }
        let path = watchable_path_v1(record.path)?;
        is_regular_file(path).then(|| path.to_owned())
    };
    let tracked = records
        .iter()
        .filter(|record| !matches!(record.index, b'?' | b'!'))
        .find_map(qualifies);
    if let Some(path) = tracked {
        return Some(GitWitnessV1 {
            path,
            untracked: false,
        });
    }
    records
        .iter()
        .filter(|record| record.index == b'?' && record.worktree == b'?')
        .find_map(qualifies)
        .map(|path| GitWitnessV1 {
            path,
            untracked: true,
        })
}

/// The per-directory rule files that can change an untracked witness's
/// status: `.gitignore` and `.gitattributes` in the repository root and in
/// every directory down to the witness's own, root first. The caller watches
/// the ones that exist (Cargo reruns on every build for a missing path).
pub fn untracked_witness_rule_files_v1(witness: &str) -> Vec<String> {
    let mut directories = vec![String::new()];
    let mut prefix = String::new();
    let mut components: Vec<&str> = witness.split('/').collect();
    components.pop();
    for component in components {
        prefix.push_str(component);
        prefix.push('/');
        directories.push(prefix.clone());
    }
    directories
        .into_iter()
        .flat_map(|directory| {
            [".gitignore", ".gitattributes"].map(|name| format!("{directory}{name}"))
        })
        .collect()
}

/// Git metadata files, named for `git rev-parse --git-path`, that a witness
/// watch adds to the always-watched HEAD, reflog, index and refs. Both live in
/// the common Git directory and can only hide untracked records, so they guard
/// the fail-safe direction (a stale `false`). The Git config is deliberately
/// not watched: every worktree of the repository shares it, so `git push -u`
/// or a new upstream in any of them would rerun the script; the config changes
/// that can turn a dirty tree clean are among the documented fail-safe gaps.
pub const WITNESS_GIT_PATHS_V1: [&str; 2] = ["info/exclude", "info/attributes"];

/// What the build script watches in the worktree, besides HEAD, its reflog,
/// the index, packed-refs and the branch ref, which it always watches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorktreeWatchV1 {
    /// Every tracked path (`git ls-files`).
    AllTracked,
    /// [`WITNESS_GIT_PATHS_V1`] and these repository-relative paths: the
    /// existing rule files of an untracked witness, root first, then the
    /// witness itself.
    Witness(Vec<String>),
}

/// The worktree watch for `status` (`git --no-optional-locks status
/// --porcelain=v1 -z --untracked-files=all`, the output the clean flag is
/// computed from). A clean tree, a build that must keep the full watch
/// (`full_watch_required`) and a status without a qualifying record keep
/// every tracked path; otherwise the witness from [`select_git_witness_v1`].
/// `is_regular_file` and `exists` probe repository-relative paths.
pub fn worktree_watch_v1(
    status: &[u8],
    full_watch_required: bool,
    is_regular_file: impl Fn(&str) -> bool,
    exists: impl Fn(&str) -> bool,
) -> WorktreeWatchV1 {
    if status.is_empty() || full_watch_required {
        return WorktreeWatchV1::AllTracked;
    }
    let Some(witness) = select_git_witness_v1(status, is_regular_file) else {
        return WorktreeWatchV1::AllTracked;
    };
    let mut paths = Vec::new();
    if witness.untracked {
        paths.extend(
            untracked_witness_rule_files_v1(&witness.path)
                .into_iter()
                .filter(|path| exists(path.as_str())),
        );
    }
    paths.push(witness.path);
    WorktreeWatchV1::Witness(paths)
}
