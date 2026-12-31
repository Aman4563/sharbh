//! Retrieval benchmark runner with the `adebench` rubric (`V-IDX-01`, #1525).
//!
//! The task corpus is external input. ADR-0023 keeps benchmark corpora out of this repository.
//!
//! The runner measures the configuration that `srx-index map` ships: FTS5 search, no embedding
//! weights, no LLM judge. It writes each history event with [`SqliteSearchIndex::retire_key`]
//! and then [`SearchIndex::index_blob`], in file order, and adds no memory logic of its own.
//! Search has no date filter, so the runner cannot apply a task's `since` or `until`.

use crate::embed::OfflineEmbedder;
use crate::store::SqliteSearchIndex;
use crate::types::{IndexError, MAX_SEARCH_LIMIT, SearchIndex};
use serde::{Deserialize, Serialize};
use srx_proto::TrustRank;
use std::collections::BTreeSet;
use std::io::Read as _;
use std::path::Path;
use std::sync::Arc;

/// Schema identifier of a task corpus.
pub const BENCH_SCHEMA: &str = "sharbh.adebench/v1";
/// Maximum size of a corpus file.
const MAX_CORPUS_BYTES: u64 = 1024 * 1024;
const MAX_HISTORY_EVENTS: usize = 10_000;
const MAX_BENCH_TASKS: usize = 2_000;
const MAX_ID_BYTES: usize = 128;
const MAX_QUERY_BYTES: usize = 1_024;

fn has_unsafe_control_or_bidi(s: &str) -> bool {
    s.chars()
        .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
}

/// Failure to load or run a corpus. A low score is not an error.
#[derive(Debug, thiserror::Error)]
pub enum BenchError {
    #[error("cannot read corpus: {0}")]
    Read(#[from] std::io::Error),
    #[error("invalid corpus: {0}")]
    Corpus(String),
    #[error(transparent)]
    Index(#[from] IndexError),
}

/// Rubric category of a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Door,
    Updates,
    Time,
    Abstention,
}

/// One write to the store, dated `YYYY-MM-DD`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub key: String,
    pub at: String,
    pub text: String,
}

/// One golden query.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BenchTask {
    pub id: String,
    pub category: Category,
    pub query: String,
    /// Phrases that the delivered text must hold.
    #[serde(default)]
    pub expect: Vec<String>,
    /// Phrases that the delivered text must not hold.
    #[serde(default)]
    pub absent: Vec<String>,
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub until: Option<String>,
}

/// Synthetic history plus golden queries.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BenchCorpus {
    pub schema: String,
    /// Number of hits delivered per query.
    pub limit: usize,
    pub history: Vec<Event>,
    pub tasks: Vec<BenchTask>,
}

impl BenchCorpus {
    /// Parses and validates a TOML corpus.
    pub fn parse(text: &str) -> Result<Self, BenchError> {
        if text.len() as u64 > MAX_CORPUS_BYTES {
            return Err(BenchError::Corpus("file exceeds 1 MiB".to_owned()));
        }
        let corpus: Self = toml::from_str(text).map_err(|e| BenchError::Corpus(e.to_string()))?;
        corpus.validate()?;
        Ok(corpus)
    }

    /// Reads a corpus file of at most 1 MiB.
    pub fn load(path: &Path) -> Result<Self, BenchError> {
        use std::path::Component;

        if path.as_os_str().is_empty()
            || path
                .to_string_lossy()
                .chars()
                .any(|c| c.is_control() || srx_proto::is_invisible_format(c))
            || path.components().any(|c| matches!(c, Component::ParentDir))
        {
            return Err(BenchError::Corpus(
                "corpus path is empty, traverses parent, or contains control/invisible chars"
                    .to_owned(),
            ));
        }
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
            && let Ok(parent_meta) = std::fs::symlink_metadata(parent)
            && (parent_meta.file_type().is_symlink() || !parent_meta.file_type().is_dir())
        {
            return Err(BenchError::Corpus(
                "corpus parent directory must not be a symlink".to_owned(),
            ));
        }
        let file = srx_sys::open_regular_read_nofollow(path)
            .map_err(|e| BenchError::Read(std::io::Error::other(e.to_string())))?;
        let meta = file.metadata()?;
        if !meta.file_type().is_file() {
            return Err(BenchError::Corpus(
                "corpus path must be a regular file".to_owned(),
            ));
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            if meta.nlink() != 1 {
                return Err(BenchError::Corpus(
                    "corpus file must not have multiple hardlinks".to_owned(),
                ));
            }
        }
        if meta.len() > MAX_CORPUS_BYTES {
            return Err(BenchError::Corpus("file exceeds 1 MiB".to_owned()));
        }
        let mut text = String::new();
        file.take(MAX_CORPUS_BYTES + 1).read_to_string(&mut text)?;
        if text.len() as u64 > MAX_CORPUS_BYTES {
            return Err(BenchError::Corpus("file exceeds 1 MiB".to_owned()));
        }
        Self::parse(&text)
    }

    fn validate(&self) -> Result<(), BenchError> {
        let fail = |detail: String| Err(BenchError::Corpus(detail));
        if self.schema != BENCH_SCHEMA {
            return fail(format!("schema must be {BENCH_SCHEMA}"));
        }
        if !(1..=MAX_SEARCH_LIMIT).contains(&self.limit) {
            return fail(format!("limit must be 1..={MAX_SEARCH_LIMIT}"));
        }
        if self.history.len() > MAX_HISTORY_EVENTS {
            return fail(format!("history exceeds {MAX_HISTORY_EVENTS} events"));
        }
        if self.tasks.len() > MAX_BENCH_TASKS {
            return fail(format!("tasks exceed {MAX_BENCH_TASKS} entries"));
        }
        for event in &self.history {
            if event.key.trim().is_empty()
                || event.key.len() > MAX_ID_BYTES
                || has_unsafe_control_or_bidi(&event.key)
            {
                return fail("history event key is invalid".to_owned());
            }
            event_ns(&event.at)?;
        }
        let mut ids = BTreeSet::new();
        for task in &self.tasks {
            let id = &task.id;
            if id.is_empty()
                || id.len() > MAX_ID_BYTES
                || id.chars().any(|c| {
                    c.is_whitespace() || c.is_control() || srx_proto::is_invisible_format(c)
                })
            {
                return fail("task id is invalid".to_owned());
            }
            if !ids.insert(id) {
                return fail(format!("duplicate task id {id}"));
            }
            if task.query.trim().is_empty()
                || task.query.len() > MAX_QUERY_BYTES
                || has_unsafe_control_or_bidi(&task.query)
            {
                return fail(format!("{id}: query is invalid"));
            }
            let since_ns = task.since.as_deref().map(event_ns).transpose()?;
            let until_ns = task.until.as_deref().map(event_ns).transpose()?;
            if let (Some(s), Some(u)) = (since_ns, until_ns)
                && s > u
            {
                return fail(format!("{id}: since date is after until date"));
            }
            let mut phrases = task.expect.iter().chain(&task.absent);
            if task.category == Category::Abstention {
                if phrases.next().is_some() {
                    return fail(format!("{id}: an abstention task takes no phrases"));
                }
            } else if task.expect.is_empty() {
                return fail(format!("{id}: expect is empty"));
            } else if phrases.any(|p| tokens(p).is_empty()) {
                return fail(format!("{id}: a phrase has no token"));
            }
        }
        Ok(())
    }
}

/// Result of one task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TaskOutcome {
    pub id: String,
    pub category: Category,
    pub passed: bool,
}

/// Score of one run; one passed task is one point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BenchReport {
    pub schema: &'static str,
    pub total: u32,
    pub max: u32,
    pub door_pts: u32,
    pub updates_pts: u32,
    pub time_pts: u32,
    pub abstention_pts: u32,
    pub used_llm_judge: bool,
    pub tasks: Vec<TaskOutcome>,
}

impl BenchReport {
    fn new(tasks: Vec<TaskOutcome>) -> Self {
        let points = |category| {
            let passed = tasks.iter().filter(|t| t.passed && t.category == category);
            u32::try_from(passed.count()).unwrap_or(u32::MAX)
        };
        let door_pts = points(Category::Door);
        let updates_pts = points(Category::Updates);
        let time_pts = points(Category::Time);
        let abstention_pts = points(Category::Abstention);
        Self {
            schema: BENCH_SCHEMA,
            total: door_pts + updates_pts + time_pts + abstention_pts,
            max: u32::try_from(tasks.len()).unwrap_or(u32::MAX),
            door_pts,
            updates_pts,
            time_pts,
            abstention_pts,
            used_llm_judge: false,
            tasks,
        }
    }

    /// Human-readable score with the failed task ids.
    pub fn summary(&self) -> String {
        let max = |category| self.tasks.iter().filter(|t| t.category == category).count();
        let failed: Vec<&str> = self
            .tasks
            .iter()
            .filter(|t| !t.passed)
            .map(|t| t.id.as_str())
            .collect();
        format!(
            "adebench rubric: {}/{} (door {}/{}, updates {}/{}, time {}/{}, abstention {}/{})\nfailed: {}",
            self.total,
            self.max,
            self.door_pts,
            max(Category::Door),
            self.updates_pts,
            max(Category::Updates),
            self.time_pts,
            max(Category::Time),
            self.abstention_pts,
            max(Category::Abstention),
            if failed.is_empty() {
                "none".to_owned()
            } else {
                failed.join(" ")
            }
        )
    }
}

/// Loads the history into a fresh in-memory index, then runs and scores every task.
pub async fn run_bench(corpus: &BenchCorpus) -> Result<BenchReport, BenchError> {
    let index = SqliteSearchIndex::open_in_memory(Arc::new(OfflineEmbedder::unavailable()))?;
    for event in &corpus.history {
        index.retire_key(&event.key)?;
        index
            .index_blob(
                &event.key,
                &event.text,
                TrustRank::RepoUnverified,
                event_ns(&event.at)?,
            )
            .await?;
    }
    let mut outcomes = Vec::with_capacity(corpus.tasks.len());
    for task in &corpus.tasks {
        let hits = index.search_rrf(&task.query, corpus.limit, 0.0).await?;
        let delivered: Vec<Vec<String>> = hits.iter().map(|h| tokens(&h.snippet)).collect();
        let holds = |phrase: &String| {
            let wanted = tokens(phrase);
            delivered
                .iter()
                .any(|hit| hit.windows(wanted.len().max(1)).any(|w| w == wanted))
        };
        let passed = match task.category {
            Category::Abstention => hits.is_empty(),
            _ => task.expect.iter().all(holds) && !task.absent.iter().any(holds),
        };
        outcomes.push(TaskOutcome {
            id: task.id.clone(),
            category: task.category,
            passed,
        });
    }
    Ok(BenchReport::new(outcomes))
}

/// Lowercase alphanumeric words; phrases match whole words only.
fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .map(str::to_lowercase)
        .collect()
}

fn days_in_month(year: i64, month: i64) -> i64 {
    let is_leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap => 29,
        2 => 28,
        _ => 0,
    }
}

/// Unix nanoseconds at UTC midnight of a `YYYY-MM-DD` date.
fn event_ns(date: &str) -> Result<i64, BenchError> {
    let invalid = || BenchError::Corpus(format!("date {date:?} is not YYYY-MM-DD"));
    let mut parts = date.split('-');
    let mut next = |width: usize| {
        parts
            .next()
            .filter(|p| p.len() == width && p.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|p| p.parse::<i64>().ok())
            .ok_or_else(invalid)
    };
    let (year, month, day) = (next(4)?, next(2)?, next(2)?);
    if parts.next().is_some()
        || !(1970..=2200).contains(&year)
        || !(1..=12).contains(&month)
        || day < 1
        || day > days_in_month(year, month)
    {
        return Err(invalid());
    }
    // Days since 1970-01-01 in the proleptic Gregorian calendar, with March as month zero.
    let year = if month <= 2 { year - 1 } else { year };
    let era = year / 400;
    let year_of_era = year - era * 400;
    let day_of_year = (153 * ((month + 9) % 12) + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    let days = era * 146_097 + day_of_era - 719_468;
    Ok(days * 86_400_000_000_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_ns_matches_known_instants() {
        assert_eq!(event_ns("1970-01-01").ok(), Some(0));
        assert_eq!(
            event_ns("2000-03-01").ok(),
            Some(951_868_800 * 1_000_000_000)
        );
        assert_eq!(
            event_ns("2026-12-30").ok(),
            Some(1_798_588_800 * 1_000_000_000)
        );
        for bad in [
            "2026-13-01",
            "2026-1-01",
            "2026-01-01-1",
            "20260101",
            "2026-02-29",
            "2026-02-31",
            "2026-04-31",
            "2026-11-31",
        ] {
            assert!(event_ns(bad).is_err(), "{bad}");
        }
        assert!(event_ns("2024-02-29").is_ok());
    }

    #[test]
    fn parse_rejects_oversized_unsafe_ids_empty_fields_and_inverted_dates() {
        let oversized = "#".repeat(MAX_CORPUS_BYTES as usize + 1);
        assert!(matches!(
            BenchCorpus::parse(&oversized),
            Err(BenchError::Corpus(_))
        ));

        let base = |history: &str, task: &str| {
            format!(
                "schema = \"sharbh.adebench/v1\"\nlimit = 5\nhistory = [{history}]\ntasks = [{task}]\n"
            )
        };
        let ok_hist = r#"{ key = "a", at = "2026-01-01", text = "ok" }"#;
        let ok_task = r#"{ id = "1", category = "door", query = "ok", expect = ["ok"] }"#;

        assert!(BenchCorpus::parse(&base(ok_hist, ok_task)).is_ok());
        assert!(
            BenchCorpus::parse(&base(
                r#"{ key = " ", at = "2026-01-01", text = "ok" }"#,
                ok_task
            ))
            .is_err()
        );
        for bad_task in [
            r#"{ id = "a b", category = "door", query = "ok", expect = ["ok"] }"#,
            "{ id = \"a\u{202E}b\", category = \"door\", query = \"ok\", expect = [\"ok\"] }",
            r#"{ id = "1", category = "door", query = "   ", expect = ["ok"] }"#,
            r#"{ id = "1", category = "time", query = "ok", expect = ["ok"], since = "2026-05-01", until = "2026-04-01" }"#,
        ] {
            assert!(
                BenchCorpus::parse(&base(ok_hist, bad_task)).is_err(),
                "must reject: {bad_task}"
            );
        }
    }

    #[cfg(unix)]
    #[test]
    fn load_rejects_hardlink_and_symlink_parent() {
        let dir = std::env::temp_dir().join(format!("srx-bench-hardening-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let real = dir.join("real");
        std::fs::create_dir_all(&real).unwrap_or_else(|e| panic!("mkdir: {e}"));
        let corpus = real.join("corpus.toml");
        let body = "schema = \"sharbh.adebench/v1\"\nlimit = 5\nhistory = []\ntasks = []\n";
        std::fs::write(&corpus, body).unwrap_or_else(|e| panic!("write: {e}"));
        assert!(BenchCorpus::load(&corpus).is_ok());

        let sym_parent = dir.join("sym");
        std::os::unix::fs::symlink(&real, &sym_parent).unwrap_or_else(|e| panic!("symlink: {e}"));
        assert!(matches!(
            BenchCorpus::load(&sym_parent.join("corpus.toml")),
            Err(BenchError::Corpus(_))
        ));

        let alias = real.join("alias.toml");
        std::fs::hard_link(&corpus, &alias).unwrap_or_else(|e| panic!("hardlink: {e}"));
        assert!(matches!(
            BenchCorpus::load(&corpus),
            Err(BenchError::Corpus(_))
        ));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
