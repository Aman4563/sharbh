//! Read-only VCS backend that uses `gix` for SHA-1 `files` and hardened `git` for SHA-256 or `reftable`.

use crate::audit::{ConfigAudit, ConfigAuditReport};
use crate::blame::{AiBlameStore, compute_patch_hash, extract_change_id_from_message};
use crate::runner::{
    DEFAULT_MAX_STDOUT_BYTES, HardenedGitRunner, RetryPolicy, oid_to_hex, parse_oid_hex,
    retry_on_sharing_violation, stderr_tail, validate_ref_name,
};
use crate::schema::validate_canonical_oid;
use crate::{
    AiBlameSpan, RangeScanBudget, RangeScanCap, RangeScanOutcome, RefBackend, SecretRangeHit,
    VcsError, VcsReader,
};
use srx_policy::{LinearSecretMatcher, SecretMatcher};
use srx_proto::{Oid, RepoHashAlgo};
use std::collections::BTreeSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

static SCAN_BLOBS_TOTAL: AtomicU64 = AtomicU64::new(0);
static SCAN_BYTES_TOTAL: AtomicU64 = AtomicU64::new(0);
static SCAN_EXHAUSTED_TOTAL: AtomicU64 = AtomicU64::new(0);

/// Returns cumulative range-scan counters `(blobs, bytes, exhausted)`.
pub fn scan_range_metrics() -> (u64, u64, u64) {
    (
        SCAN_BLOBS_TOTAL.load(Ordering::Relaxed),
        SCAN_BYTES_TOTAL.load(Ordering::Relaxed),
        SCAN_EXHAUSTED_TOTAL.load(Ordering::Relaxed),
    )
}

/// Lock-free repository reader that uses isolated `gix` reads and hardened `git` fallbacks.
pub struct GixVcsReader {
    repo_root: PathBuf,
    algo: RepoHashAlgo,
    ref_backend: RefBackend,
    use_gix: bool,
    runner: HardenedGitRunner,
    blame_store: Option<Arc<dyn AiBlameStore>>,
}

impl GixVcsReader {
    /// Opens a repository reader after it audits repository-local `.git/config`.
    pub fn open(repo_root: &Path) -> Result<Self, VcsError> {
        let audit = ConfigAudit::audit_repo(repo_root)?;
        ConfigAudit::enforce_clean(&audit)?;

        let runner = HardenedGitRunner::new();
        let algo = probe_repo_algo(&runner, repo_root)?;
        let ref_backend = probe_ref_backend(&runner, repo_root)?;
        let use_gix = algo == RepoHashAlgo::Sha1 && ref_backend == RefBackend::Files;

        if use_gix {
            let _repo = gix::open_opts(repo_root, gix::open::Options::isolated())
                .map_err(|e| VcsError::Io(e.to_string()))?;
        }

        Ok(Self {
            repo_root: repo_root.to_path_buf(),
            algo,
            ref_backend,
            use_gix,
            runner,
            blame_store: None,
        })
    }

    /// Attaches an [`AiBlameStore`] for rebase-stable `blame_ai` lookups (`VCS-05`).
    pub fn with_blame_store(mut self, store: Arc<dyn AiBlameStore>) -> Self {
        self.blame_store = Some(store);
        self
    }

    /// Overrides the retry policy for transient sharing violations (`VCS-10`).
    pub fn with_retry_policy(mut self, policy: RetryPolicy) -> Self {
        self.runner = self.runner.with_retry_policy(policy);
        self
    }

    /// Runs the static `.git/config` audit against this repository (`VCS-02`).
    pub fn audit_repo_config(&self) -> Result<ConfigAuditReport, VcsError> {
        ConfigAudit::audit_repo(&self.repo_root)
    }

    /// Counts distinct commits in the last 30 days touching any path in `paths` (`RFC-H1`).
    ///
    /// Returns `Ok(0)` for an empty `paths` slice or `max_commits == 0`, and returns
    /// [`VcsError::Timeout`] when `timeout_ms == 0` or the elapsed wall time exceeds `timeout_ms`.
    pub fn files_churn_30d(
        &self,
        paths: &[&str],
        max_commits: usize,
        timeout_ms: u64,
    ) -> Result<u32, VcsError> {
        const MAX_CHURN_PATHS: usize = 256;
        const MAX_CHURN_COMMITS: usize = 10_000;
        const MAX_CHURN_PATH_BYTES: usize = 1_024;

        if paths.is_empty() || max_commits == 0 {
            return Ok(0);
        }
        if paths.len() > MAX_CHURN_PATHS {
            return Err(VcsError::Io(format!(
                "churn path count exceeds {MAX_CHURN_PATHS}"
            )));
        }
        if timeout_ms == 0 {
            return Err(VcsError::Timeout(0));
        }
        for path in paths {
            if path.is_empty()
                || path.len() > MAX_CHURN_PATH_BYTES
                || path.starts_with('-')
                || path.starts_with(':')
                || path.contains('\\')
                || path.chars().any(srx_proto::is_invisible_or_control)
                || Path::new(path).components().any(|c| {
                    matches!(
                        c,
                        Component::ParentDir | Component::RootDir | Component::Prefix(_)
                    )
                })
            {
                return Err(VcsError::Io(format!("invalid churn path: {path}")));
            }
        }
        let deadline = Instant::now() + Duration::from_millis(timeout_ms);
        let capped_commits = max_commits.min(MAX_CHURN_COMMITS);
        let limit_arg = capped_commits.to_string();
        let mut args: Vec<&str> = Vec::with_capacity(6 + paths.len());
        args.push("log");
        args.push("--since=30.days");
        args.push("-n");
        args.push(&limit_arg);
        args.push("--format=%H");
        args.push("--");
        args.extend_from_slice(paths);
        let out = self.runner.run_utf8(&self.repo_root, &args, &[])?;
        if Instant::now() > deadline {
            return Err(VcsError::Timeout(timeout_ms));
        }
        let distinct: BTreeSet<&str> = out
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        Ok(u32::try_from(distinct.len()).unwrap_or(u32::MAX))
    }

    fn open_gix(&self) -> Result<gix::Repository, VcsError> {
        gix::open_opts(&self.repo_root, gix::open::Options::isolated())
            .map_err(|e| VcsError::Io(e.to_string()))
    }

    fn check_oid_algo(&self, oid: &Oid) -> Result<(), VcsError> {
        validate_canonical_oid(oid)?;
        if oid.algo != self.algo {
            return Err(VcsError::HashAlgoMismatch {
                expected: self.algo,
                found: oid.algo,
            });
        }
        Ok(())
    }
}

impl VcsReader for GixVcsReader {
    fn repo_algo(&self) -> Result<RepoHashAlgo, VcsError> {
        Ok(self.algo)
    }

    fn ref_backend(&self) -> Result<RefBackend, VcsError> {
        Ok(self.ref_backend)
    }

    fn resolve_ref(&self, ref_name: &str) -> Result<Option<Oid>, VcsError> {
        if ref_name != "HEAD" {
            validate_ref_name(ref_name, "ref_name")?;
        }
        if self.use_gix {
            let policy = self.runner.retry_policy();
            return retry_on_sharing_violation(policy, |_| {
                let repo = self.open_gix()?;
                let id = if ref_name == "HEAD" {
                    let head = repo.head().map_err(|e| VcsError::Io(e.to_string()))?;
                    if head.is_unborn() {
                        return Ok(None);
                    }
                    Some(
                        head.id()
                            .ok_or_else(|| VcsError::Io("HEAD resolved to empty id".to_owned()))?
                            .detach(),
                    )
                } else {
                    match repo
                        .try_find_reference(ref_name)
                        .map_err(|e| VcsError::Io(e.to_string()))?
                    {
                        Some(reference) => Some(
                            reference
                                .into_fully_peeled_id()
                                .map_err(|e| VcsError::Io(e.to_string()))?
                                .detach(),
                        ),
                        None => None,
                    }
                };
                let Some(oid) = id else {
                    return Ok(None);
                };
                Oid::from_slice(self.algo, oid.as_bytes())
                    .map(Some)
                    .ok_or_else(|| VcsError::Io("invalid OID length from gix".to_owned()))
            });
        }

        // Pure-Rust fast path for standard `.git/reftable` repositories without spawning `git`.
        if self.ref_backend == RefBackend::Reftable {
            let reftable_dir = self.repo_root.join(".git").join("reftable");
            if let Ok(meta) = std::fs::symlink_metadata(&reftable_dir)
                && meta.file_type().is_dir()
                && !meta.file_type().is_symlink()
                && std::fs::symlink_metadata(reftable_dir.join("tables.list")).is_ok()
            {
                let stack = crate::reftable::ReftableStack::load_from_reftable_dir(&reftable_dir)?;
                if let Some(oid) = stack.resolve_ref(ref_name)? {
                    self.check_oid_algo(&oid)?;
                    return Ok(Some(oid));
                }
                return Ok(None);
            }
        }

        if ref_name == "HEAD" {
            let (code, stdout, stderr) = self.runner.run_status(
                &self.repo_root,
                &["rev-parse", "--verify", "--quiet", "HEAD"],
                &[],
            )?;
            if code != 0 {
                let err = stderr_tail(&stderr).to_ascii_lowercase();
                if err.is_empty() || err.contains("needed a single revision") {
                    return Ok(None);
                }
                return Err(VcsError::SubprocessFailed {
                    exit_code: code,
                    stderr_tail: stderr_tail(&stderr),
                });
            }
            let hex = String::from_utf8_lossy(&stdout).trim().to_owned();
            if hex.is_empty() {
                return Ok(None);
            }
            let oid = parse_oid_hex(&hex)?;
            self.check_oid_algo(&oid)?;
            return Ok(Some(oid));
        }

        // Match exact refname and peel annotated tags to align with gix behavior.
        let out = self.runner.run_utf8(
            &self.repo_root,
            &[
                "for-each-ref",
                "--format=%(refname) %(if)%(*objectname)%(then)%(*objectname)%(else)%(objectname)%(end)",
                "--",
                ref_name,
            ],
            &[],
        )?;
        for line in out.lines() {
            if let Some((found_name, oid_hex)) = line.trim().split_once(' ')
                && found_name == ref_name
            {
                let oid = parse_oid_hex(oid_hex.trim())?;
                self.check_oid_algo(&oid)?;
                return Ok(Some(oid));
            }
        }
        Ok(None)
    }

    fn read_blob(&self, oid: &Oid, max_bytes: usize) -> Result<Vec<u8>, VcsError> {
        self.check_oid_algo(oid)?;
        if self.use_gix {
            let policy = self.runner.retry_policy();
            return retry_on_sharing_violation(policy, |_| {
                let repo = self.open_gix()?;
                let gix_id = gix::ObjectId::try_from(oid.as_bytes())
                    .map_err(|e| VcsError::Io(format!("invalid OID: {e}")))?;
                let header = repo
                    .find_header(gix_id)
                    .map_err(|e| VcsError::Io(e.to_string()))?;
                if header.size() > max_bytes as u64 {
                    return Err(VcsError::Io(format!(
                        "blob length {} exceeds limit {max_bytes}",
                        header.size()
                    )));
                }
                let obj = repo
                    .find_object(gix_id)
                    .map_err(|e| VcsError::Io(e.to_string()))?;
                let blob = obj
                    .try_into_blob()
                    .map_err(|e| VcsError::Io(e.to_string()))?;
                if blob.data.len() > max_bytes {
                    return Err(VcsError::Io(format!(
                        "blob length {} exceeds limit {max_bytes}",
                        blob.data.len()
                    )));
                }
                Ok(blob.data.to_vec())
            });
        }

        let hex = oid_to_hex(oid);
        let size_str = self
            .runner
            .run_utf8(&self.repo_root, &["cat-file", "-s", &hex], &[])?;
        let size: u64 = size_str
            .parse()
            .map_err(|_| VcsError::Io(format!("invalid blob size '{size_str}'")))?;
        if size > max_bytes as u64 {
            return Err(VcsError::Io(format!(
                "blob length {size} exceeds limit {max_bytes}"
            )));
        }
        let runner = if max_bytes > DEFAULT_MAX_STDOUT_BYTES {
            self.runner.clone().with_max_stdout_bytes(max_bytes)
        } else {
            self.runner.clone()
        };
        let out = runner.run(&self.repo_root, &["cat-file", "blob", &hex], &[])?;
        if out.len() > max_bytes {
            return Err(VcsError::Io(format!(
                "blob length {} exceeds limit {max_bytes}",
                out.len()
            )));
        }
        Ok(out)
    }

    fn diff_trees(&self, base: &Oid, head: &Oid) -> Result<Vec<u8>, VcsError> {
        self.check_oid_algo(base)?;
        self.check_oid_algo(head)?;
        let base_hex = oid_to_hex(base);
        let head_hex = oid_to_hex(head);
        self.runner.run(
            &self.repo_root,
            &[
                "diff",
                "--no-ext-diff",
                "--no-textconv",
                &base_hex,
                &head_hex,
                "--",
            ],
            &[],
        )
    }

    fn blame_ai(&self, path: &str, commit: &Oid) -> Result<Vec<AiBlameSpan>, VcsError> {
        validate_blame_rel_path(path)?;
        self.check_oid_algo(commit)?;
        let Some(store) = &self.blame_store else {
            return Ok(Vec::new());
        };
        let direct = store.lookup_by_commit(path, commit)?;
        if !direct.is_empty() {
            return Ok(direct);
        }

        let hex = oid_to_hex(commit);
        let (code, msg_bytes, _) = self.runner.run_status(
            &self.repo_root,
            &["log", "-1", "--format=%B", &hex, "--"],
            &[],
        )?;
        if code == 0 {
            let msg = String::from_utf8_lossy(&msg_bytes);
            if let Some(change_id) = extract_change_id_from_message(&msg) {
                let by_change = store.lookup_by_change_id(path, &change_id)?;
                if !by_change.is_empty() {
                    return Ok(by_change);
                }
            }
        }

        let (show_code, diff_bytes, _) = self.runner.run_status(
            &self.repo_root,
            &[
                "--literal-pathspecs",
                "show",
                "--no-ext-diff",
                "--no-textconv",
                "--format=",
                &hex,
                "--",
                path,
            ],
            &[],
        )?;
        if show_code == 0 && !diff_bytes.is_empty() {
            let patch_hash = compute_patch_hash(&diff_bytes);
            let by_patch = store.lookup_by_patch_hash(path, &patch_hash)?;
            if !by_patch.is_empty() {
                return Ok(by_patch);
            }
        }
        Ok(Vec::new())
    }

    fn scan_range_secrets(
        &self,
        base: &Oid,
        head: &Oid,
        budget: &RangeScanBudget,
    ) -> Result<RangeScanOutcome, VcsError> {
        self.check_oid_algo(base)?;
        self.check_oid_algo(head)?;
        let start = Instant::now();
        if budget.max_wall_ms == 0 {
            return Ok(exhausted(RangeScanCap::MaxWallMs, 0, 0));
        }
        let max_wall = Duration::from_millis(budget.max_wall_ms);
        if !verify_range_endpoints(&self.runner, &self.repo_root, base, head, start, max_wall)? {
            return Ok(exhausted(RangeScanCap::BaseMissingOrShallow, 0, 0));
        }
        if base == head {
            return Ok(RangeScanOutcome::Clean);
        }
        let commits = match list_range_commits(
            &self.runner,
            &self.repo_root,
            base,
            head,
            budget.max_commits,
            start,
            max_wall,
        )? {
            RangeStep::Ok(v) => v,
            RangeStep::Exhausted(cap) => return Ok(exhausted(cap, 0, 0)),
        };
        let matcher = LinearSecretMatcher::default();
        let blobs = match collect_unique_blobs(
            &self.runner,
            &self.repo_root,
            &commits,
            budget.max_blobs,
            &matcher,
            start,
            max_wall,
        )? {
            RangeStep::Ok(v) => v,
            RangeStep::Exhausted(cap) => return Ok(exhausted(cap, 0, 0)),
        };
        if self.use_gix {
            scan_blobs_with_gix(self, &blobs, budget, &matcher, start, max_wall)
        } else {
            scan_blobs_with_batch(self, &blobs, budget, &matcher, start, max_wall)
        }
    }
}

pub(crate) fn probe_repo_algo(
    runner: &HardenedGitRunner,
    repo_root: &Path,
) -> Result<RepoHashAlgo, VcsError> {
    let (code, stdout, stderr) =
        runner.run_status(repo_root, &["rev-parse", "--show-object-format"], &[])?;
    if code != 0 {
        let err = stderr_tail(&stderr);
        let lower = err.to_ascii_lowercase();
        if lower.contains("unrecognized") || lower.contains("unknown option") {
            return Ok(RepoHashAlgo::Sha1);
        }
        return Err(VcsError::SubprocessFailed {
            exit_code: code,
            stderr_tail: err,
        });
    }
    let fmt = String::from_utf8_lossy(&stdout);
    parse_repo_algo_label(fmt.trim())
}

pub(crate) fn probe_ref_backend(
    runner: &HardenedGitRunner,
    repo_root: &Path,
) -> Result<RefBackend, VcsError> {
    let (code, stdout, stderr) =
        runner.run_status(repo_root, &["rev-parse", "--show-ref-format"], &[])?;
    if code != 0 {
        let err = stderr_tail(&stderr);
        let lower = err.to_ascii_lowercase();
        if lower.contains("unrecognized") || lower.contains("unknown option") {
            return Ok(RefBackend::Files);
        }
        return Err(VcsError::SubprocessFailed {
            exit_code: code,
            stderr_tail: err,
        });
    }
    let fmt = String::from_utf8_lossy(&stdout);
    parse_ref_backend_label(fmt.trim())
}

fn parse_repo_algo_label(label: &str) -> Result<RepoHashAlgo, VcsError> {
    if label.eq_ignore_ascii_case("sha256") {
        Ok(RepoHashAlgo::Sha256)
    } else if label.eq_ignore_ascii_case("sha1") {
        Ok(RepoHashAlgo::Sha1)
    } else {
        Err(VcsError::Io(format!(
            "unsupported git object format '{label}'"
        )))
    }
}

fn parse_ref_backend_label(label: &str) -> Result<RefBackend, VcsError> {
    if label.eq_ignore_ascii_case("reftable") {
        Ok(RefBackend::Reftable)
    } else if label.eq_ignore_ascii_case("files") {
        Ok(RefBackend::Files)
    } else {
        Err(VcsError::Io(format!(
            "unsupported git ref backend '{label}'"
        )))
    }
}

const fn is_invisible_format(ch: char) -> bool {
    matches!(
        ch,
        '\u{00AD}'
            | '\u{034F}'
            | '\u{061C}'
            | '\u{115F}'..='\u{1160}'
            | '\u{17B4}'..='\u{17B5}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}'
            | '\u{FEFF}'
            | '\u{FFA0}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

fn validate_blame_rel_path(path: &str) -> Result<(), VcsError> {
    if path.is_empty()
        || path.len() > 1_024
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.starts_with('-')
        || path.contains('\\')
        || path
            .chars()
            .any(|c| c.is_control() || is_invisible_format(c))
        || path
            .split('/')
            .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(VcsError::Io(
            "invalid repository-relative blame path".to_owned(),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod format_probe_tests {
    use super::*;

    #[test]
    fn probe_parsers_fail_closed_on_unknown_formats() {
        assert_eq!(parse_repo_algo_label("sha1").ok(), Some(RepoHashAlgo::Sha1));
        assert_eq!(
            parse_repo_algo_label("sha256").ok(),
            Some(RepoHashAlgo::Sha256)
        );
        assert!(parse_repo_algo_label("sha512").is_err());
        assert!(parse_repo_algo_label("").is_err());

        assert_eq!(
            parse_ref_backend_label("files").ok(),
            Some(RefBackend::Files)
        );
        assert_eq!(
            parse_ref_backend_label("reftable").ok(),
            Some(RefBackend::Reftable)
        );
        assert!(parse_ref_backend_label("packed").is_err());
        assert!(parse_ref_backend_label("").is_err());
    }

    #[test]
    fn blame_path_validation_rejects_traversal_abs_dash_controls_and_bidi() {
        assert!(validate_blame_rel_path("crates/srx-vcs/src/lib.rs").is_ok());
        for bad in [
            "",
            "/etc/passwd",
            "-flag",
            "../secret.rs",
            "a/../b.rs",
            "a\\b.rs",
            "src/foo\n.rs",
            "src/foo\u{202E}.rs",
        ] {
            assert!(
                validate_blame_rel_path(bad).is_err(),
                "expected rejection for {bad:?}"
            );
        }
    }
}

enum RangeStep<T> {
    Ok(T),
    Exhausted(RangeScanCap),
}

fn exhausted(cap: RangeScanCap, scanned_blobs: u32, scanned_bytes: u64) -> RangeScanOutcome {
    SCAN_EXHAUSTED_TOTAL.fetch_add(1, Ordering::Relaxed);
    RangeScanOutcome::ResourceExhausted {
        cap,
        scanned_blobs,
        scanned_bytes,
    }
}

fn remaining_wall(start: Instant, max_wall: Duration) -> Option<Duration> {
    max_wall.checked_sub(start.elapsed())
}

fn is_timeout_err(err: &VcsError) -> bool {
    matches!(err, VcsError::Io(msg) if msg.contains("timed out"))
}

fn verify_range_endpoints(
    runner: &HardenedGitRunner,
    repo_root: &Path,
    base: &Oid,
    head: &Oid,
    start: Instant,
    max_wall: Duration,
) -> Result<bool, VcsError> {
    let Some(rem) = remaining_wall(start, max_wall) else {
        return Ok(false);
    };
    if repo_root.join(".git").join("shallow").exists() {
        return Ok(false);
    }
    let timed = runner.clone().with_timeout(rem);
    let (sh_code, sh_out, _) =
        timed.run_status(repo_root, &["rev-parse", "--is-shallow-repository"], &[])?;
    if sh_code == 0 && String::from_utf8_lossy(&sh_out).trim() == "true" {
        return Ok(false);
    }
    for oid in [base, head] {
        let Some(rem) = remaining_wall(start, max_wall) else {
            return Ok(false);
        };
        let target = format!("{}^{{commit}}", oid_to_hex(oid));
        let (code, _, _) = runner.clone().with_timeout(rem).run_status(
            repo_root,
            &["cat-file", "-e", &target],
            &[],
        )?;
        if code != 0 {
            return Ok(false);
        }
    }
    Ok(true)
}

fn list_range_commits(
    runner: &HardenedGitRunner,
    repo_root: &Path,
    base: &Oid,
    head: &Oid,
    max_commits: u32,
    start: Instant,
    max_wall: Duration,
) -> Result<RangeStep<Vec<Oid>>, VcsError> {
    let Some(rem) = remaining_wall(start, max_wall) else {
        return Ok(RangeStep::Exhausted(RangeScanCap::MaxWallMs));
    };
    let max_count_arg = format!("--max-count={}", u64::from(max_commits).saturating_add(1));
    let range_arg = format!("{}..{}", oid_to_hex(base), oid_to_hex(head));
    let timed = runner.clone().with_timeout(rem);
    let (code, stdout, _) =
        match timed.run_status(repo_root, &["rev-list", &max_count_arg, &range_arg], &[]) {
            Ok(res) => res,
            Err(e) if is_timeout_err(&e) => {
                return Ok(RangeStep::Exhausted(RangeScanCap::MaxWallMs));
            }
            Err(e) => return Err(e),
        };
    if code != 0 {
        return Ok(RangeStep::Exhausted(RangeScanCap::BaseMissingOrShallow));
    }
    let mut commits = Vec::new();
    for line in String::from_utf8_lossy(&stdout).lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        commits.push(parse_oid_hex(trimmed)?);
    }
    if commits.len() > max_commits as usize {
        return Ok(RangeStep::Exhausted(RangeScanCap::MaxCommits));
    }
    Ok(RangeStep::Ok(commits))
}

struct PendingBlob {
    commit_oid: Oid,
    blob_oid: Oid,
    path_redacted: String,
}

fn is_zero_oid_hex(hex: &str) -> bool {
    !hex.is_empty() && hex.bytes().all(|b| b == b'0')
}

fn sanitize_redacted_path(matcher: &LinearSecretMatcher, raw: &str) -> String {
    let (redacted, _) = matcher.redact(raw);
    redacted
        .chars()
        .filter(|c| !c.is_control() && !srx_proto::is_invisible_format(*c))
        .collect()
}

fn collect_unique_blobs(
    runner: &HardenedGitRunner,
    repo_root: &Path,
    commits: &[Oid],
    max_blobs: u32,
    matcher: &LinearSecretMatcher,
    start: Instant,
    max_wall: Duration,
) -> Result<RangeStep<Vec<PendingBlob>>, VcsError> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for commit in commits {
        let Some(rem) = remaining_wall(start, max_wall) else {
            return Ok(RangeStep::Exhausted(RangeScanCap::MaxWallMs));
        };
        let hex = oid_to_hex(commit);
        let raw_bytes = match runner.clone().with_timeout(rem).run(
            repo_root,
            &[
                "diff-tree",
                "--root",
                "-m",
                "-r",
                "--no-commit-id",
                "--raw",
                "--no-renames",
                "-z",
                &hex,
            ],
            &[],
        ) {
            Ok(b) => b,
            Err(e) if is_timeout_err(&e) => {
                return Ok(RangeStep::Exhausted(RangeScanCap::MaxWallMs));
            }
            Err(e) => return Err(e),
        };
        let mut fields = raw_bytes.split(|&b| b == 0);
        while let Some(meta_raw) = fields.next() {
            let meta = String::from_utf8_lossy(meta_raw);
            let meta = meta.trim_start_matches('\n');
            if !meta.starts_with(':') {
                continue;
            }
            let Some(path_raw) = fields.next() else {
                break;
            };
            let parts: Vec<&str> = meta.trim_start_matches(':').split_whitespace().collect();
            if parts.len() < 5 {
                continue;
            }
            let new_mode = parts[1];
            let new_oid_hex = parts[3];
            if !matches!(new_mode, "100644" | "100755") || is_zero_oid_hex(new_oid_hex) {
                continue;
            }
            let blob_oid = parse_oid_hex(new_oid_hex)?;
            if !seen.insert(oid_to_hex(&blob_oid)) {
                continue;
            }
            if out.len() >= max_blobs as usize {
                return Ok(RangeStep::Exhausted(RangeScanCap::MaxBlobs));
            }
            let path_redacted = sanitize_redacted_path(matcher, &String::from_utf8_lossy(path_raw));
            out.push(PendingBlob {
                commit_oid: *commit,
                blob_oid,
                path_redacted,
            });
        }
    }
    Ok(RangeStep::Ok(out))
}

#[allow(clippy::too_many_arguments)]
fn scan_reader_chunked<R: Read>(
    reader: &mut R,
    total_len: u64,
    blob: &PendingBlob,
    budget: &RangeScanBudget,
    matcher: &LinearSecretMatcher,
    start: Instant,
    max_wall: Duration,
    hits: &mut Vec<SecretRangeHit>,
    seen_hits: &mut BTreeSet<(String, String, u64)>,
) -> Result<Option<RangeScanCap>, VcsError> {
    let chunk_cap = budget.chunk_bytes.max(1);
    let overlap_cap = budget.overlap_bytes.min(chunk_cap.saturating_sub(1));
    let mut prev_tail: Vec<u8> = Vec::with_capacity(overlap_cap);
    let mut chunk_buf = vec![0u8; chunk_cap];
    let mut window = Vec::with_capacity(overlap_cap.saturating_add(chunk_cap));
    let mut consumed: u64 = 0;

    while consumed < total_len {
        if start.elapsed() >= max_wall {
            return Ok(Some(RangeScanCap::MaxWallMs));
        }
        let want = (total_len - consumed).min(chunk_cap as u64) as usize;
        let mut read_total = 0usize;
        while read_total < want {
            let n = reader
                .read(&mut chunk_buf[read_total..want])
                .map_err(|e| VcsError::Io(format!("read blob chunk failed: {e}")))?;
            if n == 0 {
                break;
            }
            read_total += n;
        }
        if read_total == 0 {
            break;
        }
        let window_start = consumed.saturating_sub(prev_tail.len() as u64);
        window.clear();
        window.extend_from_slice(&prev_tail);
        window.extend_from_slice(&chunk_buf[..read_total]);
        let next_consumed = consumed.saturating_add(read_total as u64);
        let is_last_window = next_consumed >= total_len;
        let safe_match_end = if is_last_window || overlap_cap == 0 {
            usize::MAX
        } else {
            window.len().saturating_sub(overlap_cap)
        };
        let lossy = String::from_utf8_lossy(&window);
        for m in matcher.find_matches(lossy.as_bytes()) {
            // Defer matches inside the trailing overlap until the next window has full prefix context.
            if m.byte_offset >= safe_match_end {
                continue;
            }
            let abs_offset = window_start.saturating_add(m.byte_offset as u64);
            let key = (oid_to_hex(&blob.blob_oid), m.rule_id.to_owned(), abs_offset);
            if seen_hits.insert(key) {
                hits.push(SecretRangeHit {
                    commit_oid: blob.commit_oid,
                    blob_oid: blob.blob_oid,
                    path_redacted: blob.path_redacted.clone(),
                    rule_id: m.rule_id.to_owned(),
                    byte_offset: abs_offset,
                });
            }
        }
        if overlap_cap > 0 {
            let tail_start = window.len().saturating_sub(overlap_cap);
            prev_tail.clear();
            prev_tail.extend_from_slice(&window[tail_start..]);
        }
        consumed = next_consumed;
    }
    Ok(None)
}

fn scan_blobs_with_gix(
    reader: &GixVcsReader,
    blobs: &[PendingBlob],
    budget: &RangeScanBudget,
    matcher: &LinearSecretMatcher,
    start: Instant,
    max_wall: Duration,
) -> Result<RangeScanOutcome, VcsError> {
    let repo = reader.open_gix()?;
    let mut hits = Vec::new();
    let mut seen_hits = BTreeSet::new();
    let mut scanned_blobs = 0u32;
    let mut scanned_bytes = 0u64;

    for blob in blobs {
        if start.elapsed() >= max_wall {
            return Ok(exhausted(
                RangeScanCap::MaxWallMs,
                scanned_blobs,
                scanned_bytes,
            ));
        }
        let gix_id = gix::ObjectId::try_from(blob.blob_oid.as_bytes())
            .map_err(|e| VcsError::Io(format!("invalid blob OID: {e}")))?;
        let header = repo
            .find_header(gix_id)
            .map_err(|e| VcsError::Io(e.to_string()))?;
        let size = header.size();
        if size > budget.max_single_blob_bytes {
            return Ok(exhausted(
                RangeScanCap::MaxSingleBlobBytes,
                scanned_blobs,
                scanned_bytes,
            ));
        }
        if scanned_bytes.saturating_add(size) > budget.max_total_bytes {
            return Ok(exhausted(
                RangeScanCap::MaxTotalBytes,
                scanned_blobs,
                scanned_bytes,
            ));
        }
        let obj = repo
            .find_object(gix_id)
            .map_err(|e| VcsError::Io(e.to_string()))?;
        let data = obj
            .try_into_blob()
            .map_err(|e| VcsError::Io(e.to_string()))?;
        let mut cursor = std::io::Cursor::new(data.data.as_slice());
        if let Some(cap) = scan_reader_chunked(
            &mut cursor,
            data.data.len() as u64,
            blob,
            budget,
            matcher,
            start,
            max_wall,
            &mut hits,
            &mut seen_hits,
        )? {
            return Ok(exhausted(cap, scanned_blobs, scanned_bytes));
        }
        scanned_blobs = scanned_blobs.saturating_add(1);
        scanned_bytes = scanned_bytes.saturating_add(size);
        SCAN_BLOBS_TOTAL.fetch_add(1, Ordering::Relaxed);
        SCAN_BYTES_TOTAL.fetch_add(size, Ordering::Relaxed);
    }

    if hits.is_empty() {
        Ok(RangeScanOutcome::Clean)
    } else {
        Ok(RangeScanOutcome::Hits(hits))
    }
}

fn kill_and_wait(child: &mut std::process::Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn scan_blobs_with_batch(
    reader: &GixVcsReader,
    blobs: &[PendingBlob],
    budget: &RangeScanBudget,
    matcher: &LinearSecretMatcher,
    start: Instant,
    max_wall: Duration,
) -> Result<RangeScanOutcome, VcsError> {
    let mut child = reader
        .runner
        .spawn_piped(&reader.repo_root, &["cat-file", "--batch"], &[])?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| VcsError::Io("missing cat-file stdin".to_owned()))?;
    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| VcsError::Io("missing cat-file stdout".to_owned()))?;
    let mut out_reader = BufReader::new(stdout);
    let mut line = String::new();
    let mut hits = Vec::new();
    let mut seen_hits = BTreeSet::new();
    let mut scanned_blobs = 0u32;
    let mut scanned_bytes = 0u64;

    for blob in blobs {
        if start.elapsed() >= max_wall {
            drop(stdin);
            kill_and_wait(&mut child);
            return Ok(exhausted(
                RangeScanCap::MaxWallMs,
                scanned_blobs,
                scanned_bytes,
            ));
        }
        let hex = oid_to_hex(&blob.blob_oid);
        if let Err(e) = writeln!(stdin, "{hex}").and_then(|()| stdin.flush()) {
            drop(stdin);
            kill_and_wait(&mut child);
            return Err(VcsError::Io(format!("cat-file stdin write failed: {e}")));
        }
        line.clear();
        if let Err(e) = out_reader.read_line(&mut line) {
            drop(stdin);
            kill_and_wait(&mut child);
            return Err(VcsError::Io(format!("cat-file header read failed: {e}")));
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 3 || parts[1] != "blob" {
            drop(stdin);
            kill_and_wait(&mut child);
            return Err(VcsError::Io(format!(
                "unexpected cat-file header: {}",
                line.trim()
            )));
        }
        let Ok(size) = parts[2].parse::<u64>() else {
            drop(stdin);
            kill_and_wait(&mut child);
            return Err(VcsError::Io(format!(
                "invalid cat-file blob size: {}",
                parts[2]
            )));
        };
        if size > budget.max_single_blob_bytes {
            drop(stdin);
            kill_and_wait(&mut child);
            return Ok(exhausted(
                RangeScanCap::MaxSingleBlobBytes,
                scanned_blobs,
                scanned_bytes,
            ));
        }
        if scanned_bytes.saturating_add(size) > budget.max_total_bytes {
            drop(stdin);
            kill_and_wait(&mut child);
            return Ok(exhausted(
                RangeScanCap::MaxTotalBytes,
                scanned_blobs,
                scanned_bytes,
            ));
        }
        let mut limited = (&mut out_reader).take(size);
        let cap_opt = scan_reader_chunked(
            &mut limited,
            size,
            blob,
            budget,
            matcher,
            start,
            max_wall,
            &mut hits,
            &mut seen_hits,
        )?;
        if let Some(cap) = cap_opt {
            drop(stdin);
            kill_and_wait(&mut child);
            return Ok(exhausted(cap, scanned_blobs, scanned_bytes));
        }
        let mut trailing = [0u8; 1];
        let _ = out_reader.read_exact(&mut trailing);
        scanned_blobs = scanned_blobs.saturating_add(1);
        scanned_bytes = scanned_bytes.saturating_add(size);
        SCAN_BLOBS_TOTAL.fetch_add(1, Ordering::Relaxed);
        SCAN_BYTES_TOTAL.fetch_add(size, Ordering::Relaxed);
    }

    drop(stdin);
    let _ = child.wait();
    if hits.is_empty() {
        Ok(RangeScanOutcome::Clean)
    } else {
        Ok(RangeScanOutcome::Hits(hits))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    fn run_git(dir: &Path, args: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        let out = Command::new("git")
            .current_dir(dir)
            .args(["-c", "commit.gpgsign=false"])
            .args(args)
            .output()?;
        if !out.status.success() {
            return Err(format!(
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            )
            .into());
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }

    fn init_temp_repo(tag: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "srx-vcs-range-{tag}-{}-{stamp}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        run_git(&dir, &["init", "-b", "main"])?;
        run_git(&dir, &["config", "user.name", "Test User"])?;
        run_git(&dir, &["config", "user.email", "test@example.com"])?;
        Ok(dir)
    }

    #[test]
    fn vcs_range_scan_catches_older_blob_and_overlap() -> Result<(), Box<dyn std::error::Error>> {
        let dir = init_temp_repo("overlap")?;
        std::fs::write(dir.join("base.txt"), b"clean\n")?;
        run_git(&dir, &["add", "."])?;
        run_git(&dir, &["commit", "-m", "c1"])?;
        let c1 = parse_oid_hex(&run_git(&dir, &["rev-parse", "HEAD"])?)?;

        let old_secret = format!("token = {}{}\n", "ghp_", "0123456789abcdef012345");
        let split_secret = format!("{}{}", "sk-proj-", "boundarysecret987654");
        let mut big_buf = vec![b' '; 64 * 1024 - 4];
        big_buf.extend_from_slice(split_secret.as_bytes());
        big_buf.extend_from_slice(&vec![b'z'; 1024]);
        std::fs::write(dir.join("old.txt"), old_secret.as_bytes())?;
        std::fs::write(dir.join("big.txt"), &big_buf)?;
        run_git(&dir, &["add", "."])?;
        run_git(&dir, &["commit", "-m", "c2"])?;

        std::fs::remove_file(dir.join("old.txt"))?;
        std::fs::remove_file(dir.join("big.txt"))?;
        run_git(&dir, &["add", "-A"])?;
        run_git(&dir, &["commit", "-m", "c3"])?;
        let c3 = parse_oid_hex(&run_git(&dir, &["rev-parse", "HEAD"])?)?;

        let reader = GixVcsReader::open(&dir)?;
        let outcome = reader.scan_range_secrets(&c1, &c3, &RangeScanBudget::default())?;
        let _ = std::fs::remove_dir_all(&dir);

        let RangeScanOutcome::Hits(hits) = outcome else {
            return Err(format!("expected Hits, got {outcome:?}").into());
        };
        assert_eq!(hits.len(), 2);
        let serialized = serde_json::to_string(&hits)?;
        assert!(!serialized.contains("0123456789abcdef"));
        assert!(!serialized.contains("boundarysecret"));
        assert!(hits.iter().any(|h| h.rule_id == "SECRET_GITHUB_GHP"));
        assert!(hits.iter().any(|h| {
            h.rule_id == "SECRET_OPENAI_PROJ_KEY" && h.byte_offset == (64 * 1024 - 4) as u64
        }));
        Ok(())
    }

    #[test]
    fn vcs_range_scan_returns_exhausted_on_all_caps() -> Result<(), Box<dyn std::error::Error>> {
        let dir = init_temp_repo("caps")?;
        std::fs::write(dir.join("a.txt"), b"hello world\n")?;
        run_git(&dir, &["add", "."])?;
        run_git(&dir, &["commit", "-m", "c1"])?;
        let c1 = parse_oid_hex(&run_git(&dir, &["rev-parse", "HEAD"])?)?;

        std::fs::write(dir.join("b.txt"), vec![b'b'; 200])?;
        run_git(&dir, &["add", "."])?;
        run_git(&dir, &["commit", "-m", "c2"])?;
        std::fs::write(dir.join("c.txt"), vec![b'c'; 200])?;
        run_git(&dir, &["add", "."])?;
        run_git(&dir, &["commit", "-m", "c3"])?;
        let c3 = parse_oid_hex(&run_git(&dir, &["rev-parse", "HEAD"])?)?;

        let reader = GixVcsReader::open(&dir)?;
        let cases = [
            (
                RangeScanBudget {
                    max_commits: 1,
                    ..RangeScanBudget::default()
                },
                RangeScanCap::MaxCommits,
            ),
            (
                RangeScanBudget {
                    max_blobs: 1,
                    ..RangeScanBudget::default()
                },
                RangeScanCap::MaxBlobs,
            ),
            (
                RangeScanBudget {
                    max_total_bytes: 250,
                    ..RangeScanBudget::default()
                },
                RangeScanCap::MaxTotalBytes,
            ),
            (
                RangeScanBudget {
                    max_single_blob_bytes: 100,
                    ..RangeScanBudget::default()
                },
                RangeScanCap::MaxSingleBlobBytes,
            ),
            (
                RangeScanBudget {
                    max_wall_ms: 0,
                    ..RangeScanBudget::default()
                },
                RangeScanCap::MaxWallMs,
            ),
        ];
        for (budget, expected_cap) in cases {
            match reader.scan_range_secrets(&c1, &c3, &budget)? {
                RangeScanOutcome::ResourceExhausted { cap, .. } => assert_eq!(cap, expected_cap),
                other => return Err(format!("expected {expected_cap:?}, got {other:?}").into()),
            }
        }
        let missing =
            Oid::from_slice(RepoHashAlgo::Sha1, &[0xab; 20]).ok_or("invalid test sha1 oid")?;
        match reader.scan_range_secrets(&missing, &c3, &RangeScanBudget::default())? {
            RangeScanOutcome::ResourceExhausted { cap, .. } => {
                assert_eq!(cap, RangeScanCap::BaseMissingOrShallow)
            }
            other => return Err(format!("expected BaseMissingOrShallow, got {other:?}").into()),
        }
        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn files_churn_30d_counts_distinct_commits_and_enforces_timeout()
    -> Result<(), Box<dyn std::error::Error>> {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("srx-vcs-churn-{}-{nanos}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir)?;
        let git = |args: &[&str]| -> Result<(), Box<dyn std::error::Error>> {
            let status = std::process::Command::new("git")
                .current_dir(&dir)
                .args(args)
                .status()?;
            if !status.success() {
                return Err(format!("git {args:?} failed: {status}").into());
            }
            Ok(())
        };
        git(&["init", "-q"])?;
        git(&["config", "user.name", "Test User"])?;
        git(&["config", "user.email", "test@example.com"])?;
        git(&["config", "commit.gpgsign", "false"])?;

        std::fs::write(dir.join("a.rs"), "fn a() {}\n")?;
        git(&["add", "a.rs"])?;
        git(&["commit", "-q", "-m", "c1"])?;

        std::fs::write(dir.join("a.rs"), "fn a() { let _ = 1; }\n")?;
        std::fs::write(dir.join("b.rs"), "fn b() {}\n")?;
        git(&["add", "a.rs", "b.rs"])?;
        git(&["commit", "-q", "-m", "c2"])?;

        let reader = GixVcsReader::open(&dir)?;
        assert_eq!(reader.files_churn_30d(&[], 2_000, 5_000)?, 0);
        assert_eq!(
            reader.files_churn_30d(&["a.rs", "b.rs"], 2_000, 0),
            Err(VcsError::Timeout(0))
        );
        // c1 touched a.rs, c2 touched both a.rs and b.rs => 2 distinct commits.
        assert_eq!(reader.files_churn_30d(&["a.rs", "b.rs"], 2_000, 5_000)?, 2);
        assert_eq!(reader.files_churn_30d(&["b.rs"], 2_000, 5_000)?, 1);

        for bad in [
            ":(glob)**",
            "/etc/passwd",
            r"a\b.rs",
            "a\u{202E}b.rs",
            "../a.rs",
            "-n",
        ] {
            assert!(
                reader.files_churn_30d(&[bad], 2_000, 5_000).is_err(),
                "must reject {bad:?}"
            );
        }
        let too_many: Vec<&str> = vec!["a.rs"; 257];
        assert!(reader.files_churn_30d(&too_many, 2_000, 5_000).is_err());

        let _ = std::fs::remove_dir_all(&dir);
        Ok(())
    }
}
