//! Trigram-gated text search layer (spec part A, sections 2-3).
//!
//! Each query runs a recursive walk below the search root (via
//! [`DirCache`]). Per file, a trigram signature is kept current (re-indexed
//! on mtime/param change, dropped when the file disappears) and a mirrored,
//! normalised copy is written for line-faithful matching. The query's
//! signature gates which files are actually searched (`matches_at_least`);
//! the normalised query is then substring-matched line by line in the mirror,
//! and hit line numbers map straight onto the original file. File searches
//! run as executor tasks under a wall-clock budget (sections 3).
use std::collections::{BTreeMap, HashMap};
use std::collections::VecDeque;
use std::fs::{create_dir_all, read, read_to_string, write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::Relaxed;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use futures::StreamExt;
use futures::stream::FuturesUnordered;
use rayon::prelude::*;
use serde_json::Value::{Object, String as JsonString};
use serde_json::{json, Map};
use tokio::select;

use crate::core::layer::{Layer, LayerContext, LayerStage, LayerStatus};
use crate::core::layer::LayerStage::Generate;
use crate::core::persistence::LayerStorage;
use crate::core::query::Query;
use crate::core::result::{ResultEntry, ResultSet};
use crate::layers::corpus_files::{
    collect_files, confirmed_removed, FileEntry, MAX_FILE_SIZE,
};
use crate::layers::dir_cache::DirCache;

use super::index::{delete_entry, load_all, now_ns, store_entry, IndexEntry};
use super::normalize::{normalize, normalize_bytes};
use super::signature::{file_trigrams, query_trigrams, DEFAULT_PRUNE_MIN_COUNT, DEFAULT_PRUNE_RATIO};
use super::trie::{matches_at_least, CellMask, CompactTrie, QueryMask, TrieParams};
use super::vocab::Vocab;

const DIR_CACHE_CAPACITY: usize = 4096;
const MAX_RUNTIME: Duration = Duration::from_secs(60);
const START_CUTOFF_RATIO: f64 = 0.9;
/// Default fraction of query trigrams a file must contain to be searched.
const DEFAULT_MIN_MATCH_RATIO: f64 = 0.8;
/// Tunable thresholds; defaults follow the spec.
#[derive(Clone, Copy)]
struct Config {
    min_match_ratio: f64,
    prune_ratio: f64,
    prune_min_count: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            min_match_ratio: DEFAULT_MIN_MATCH_RATIO,
            prune_ratio: DEFAULT_PRUNE_RATIO,
            prune_min_count: DEFAULT_PRUNE_MIN_COUNT,
        }
    }
}
/// State shared across queries; built once from the layer's storage.
struct SharedState {
    vocab: RwLock<Vocab>,
    index: RwLock<HashMap<String, IndexEntry>>,
    mirror_dir: PathBuf,
    storage: Arc<LayerStorage>,
}
/// A file that passed the signature gate and should be searched.
struct Candidate {
    rel_path: String,
    abs_path: PathBuf,
    mirror_path: PathBuf,
}
/// (Re-)indexes one file: normalise, mirror, build + persist signature.
/// Returns the file's expanded mask, or `None` on an I/O error. Runs on
/// the CPU executor, in parallel with other files' reindexing.
///
/// `norm_mirror_nanos` accumulates time spent reading, normalising and
/// mirroring the file; `signature_nanos` accumulates time spent
/// extracting trigrams and building the signature trie.
fn reindex(
    state: &SharedState,
    params: TrieParams,
    cfg: Config,
    rel: &str,
    abs: &Path,
    mtime: u64,
    norm_mirror_nanos: &AtomicU64,
    signature_nanos: &AtomicU64,
) -> Option<CellMask> {
    let t0 = Instant::now();
    let bytes = read(abs).ok()?;
    let norm = normalize_bytes(&bytes).unwrap_or_default();
    let mirror = state.mirror_dir.join(rel);
    if let Some(parent) = mirror.parent() {
        let _ = create_dir_all(parent);
    }
    let _ = write(&mirror, &norm);
    norm_mirror_nanos.fetch_add(t0.elapsed().as_nanos() as u64, Relaxed);
    let t1 = Instant::now();
    let trigrams = file_trigrams(&norm, cfg.prune_ratio, cfg.prune_min_count);
    let keys = {
        let mut v = state.vocab.write().unwrap();
        let (keys, changed) = v.intern_all(&trigrams).ok()?;
        if changed {
            let _ = v.persist();
        }
        keys
    };
    let trie = CompactTrie::build(params, keys).ok()?;
    let mask = trie.expand();
    signature_nanos.fetch_add(t1.elapsed().as_nanos() as u64, Relaxed);
    let indexed_at = now_ns();
    let _ = store_entry(&state.storage, rel, mtime, indexed_at, &trie);
    state
        .index
        .write()
        .unwrap()
        .insert(
            rel.to_string(),
            IndexEntry {
                mtime_ns: mtime,
                indexed_at,
                mask: mask.clone(),
            },
        );
    Some(mask)
}
/// Removes index entries whose files are confirmed absent within the search scope.
fn prune_deleted(state: &SharedState, document_root: &Path, prefix: &str) {
    let rels: Vec<String> = {
        let idx = state.index.read().unwrap();
        idx.keys()
            .filter(|rel| Path::new(rel).starts_with(Path::new(prefix)))
            .cloned()
            .collect()
    };
    for rel in rels {
        if confirmed_removed(&document_root.join(&rel)) {
            let _ = delete_entry(&state.storage, &rel);
            state.index.write().unwrap().remove(&rel);
        }
    }
}
/// Reads the mirror and original, returning `(line_no, original_text)` for
/// every normalised line that contains `needle` (one entry per line).
fn search_file(mirror: &Path, abs: &Path, needle: &str) -> Vec<(usize, String)> {
    let norm = read_to_string(mirror).unwrap_or_default();
    if norm.is_empty() {
        return Vec::new();
    }
    let orig = read_to_string(abs).unwrap_or_default();
    let orig_lines: Vec<&str> = orig.split('\n').collect();
    let mut out = Vec::new();
    for (i, nline) in norm.split('\n').enumerate() {
        if !nline.is_empty() && nline.contains(needle) {
            let text = orig_lines.get(i).copied().unwrap_or("").trim().to_string();
            out.push((i + 1, text));
        }
    }
    out
}
/// Maximum length (in chars) of a line returned in a result match.
const MAX_LINE_LEN: usize = 200;
/// Truncates `line` to `MAX_LINE_LEN` chars if needed, replacing the middle
/// with an ellipsis (prefix + … + postfix).
fn truncate_line_middle(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    if chars.len() <= MAX_LINE_LEN {
        return line.to_string();
    }
    let keep = MAX_LINE_LEN - 3;
    let prefix_len = keep.div_ceil(2);
    let postfix_len = keep - prefix_len;
    let prefix: String = chars[..prefix_len].iter().collect();
    let postfix: String = chars[chars.len() - postfix_len..].iter().collect();
    format!("{prefix}...{postfix}")
}
/// Trigram-gated text search layer.
pub struct TrigramLayer {
    cache: Arc<DirCache>,
    params: TrieParams,
    cfg: Config,
    state: OnceLock<Arc<SharedState>>,
}
impl TrigramLayer {
    pub fn new() -> Self {
        let params = TrieParams::new(16, 0, 4).expect("valid default trie params");
        Self {
            cache: Arc::new(DirCache::new(DIR_CACHE_CAPACITY)),
            params,
            cfg: Config::default(),
            state: OnceLock::new(),
        }
    }
    /// Lazily builds the shared state from this run's storage (same storage
    /// across runs). Best-effort: a failed load yields an empty index.
    /// Returned as an `Arc` so it can be moved into executor closures.
    fn state(&self, ctx: &LayerContext) -> Arc<SharedState> {
        self.state
            .get_or_init(|| {
                let storage = ctx.storage.clone();
                let vocab_path = storage
                    .path_for("vocab.bin")
                    .unwrap_or_else(|_| PathBuf::from("vocab.bin"));
                let mirror_dir = storage
                    .path_for("mirror")
                    .unwrap_or_else(|_| PathBuf::from("mirror"));
                let vocab = Vocab::load_or_new(&vocab_path, self.params);
                let index = load_all(&storage, self.params).unwrap_or_default();
                Arc::new(SharedState {
                    vocab: RwLock::new(vocab),
                    index: RwLock::new(index),
                    mirror_dir,
                    storage,
                })
            })
            .clone()
    }
}
impl Default for TrigramLayer {
    fn default() -> Self {
        Self::new()
    }
}
#[async_trait]
impl Layer for TrigramLayer {
    fn id(&self) -> &str {
        "trigram"
    }
    fn stage(&self) -> LayerStage {
        Generate
    }
    fn applies(&self, query: &Query) -> bool {
        query.has("query")
    }
    async fn run(
        &self,
        query: &Query,
        result_set: &ResultSet,
        ctx: &LayerContext,
    ) -> LayerStatus {
        let mut status = LayerStatus::new(self.id(), self.stage());
        let Some(text) = query.get_str("query") else {
            status.skipped = true;
            return status;
        };
        let query_norm = normalize(text);
        let needle = query_norm.replace('\n', " ");
        let needle = needle.trim().to_string();
        if needle.is_empty() {
            status.skipped = true;
            return status;
        }
        let state = self.state(ctx);
        let (search_root, rel_prefix) = query.resolve_search_root();
        let cache_stats_before = self.cache.stats();
        let document_root = query.document_root().to_path_buf();
        let cache = Arc::clone(&self.cache);
        let params = self.params;
        let cfg = self.cfg;
        let state_bg = Arc::clone(&state);
        let query_norm_bg = query_norm.clone();
        let root_bg = search_root.clone();
        let prefix_bg = rel_prefix.clone();
        let doc_root_bg = document_root.clone();
        let norm_mirror_nanos = Arc::new(AtomicU64::new(0));
        let signature_nanos = Arc::new(AtomicU64::new(0));
        let norm_mirror_nanos_bg = Arc::clone(&norm_mirror_nanos);
        let signature_nanos_bg = Arc::clone(&signature_nanos);
        let indexing: Option<(Vec<Candidate>, f64)> = ctx
            .cpu
            .spawn(move || {
                let vocab_created = state_bg.vocab.read().unwrap().created_at();
                let traversal_start = Instant::now();
                let files = collect_files(&cache, &root_bg, &prefix_bg);
                let traversal_ms = traversal_start.elapsed().as_secs_f64() * 1000.0;
                let visited: Vec<FileEntry> = files
                    .into_par_iter()
                    .filter(|f| f.size <= MAX_FILE_SIZE)
                    .filter(|f| {
                        let stale = {
                            let idx = state_bg.index.read().unwrap();
                            match idx.get(&f.rel) {
                                None => true,
                                Some(e) => {
                                    e.mtime_ns != f.mtime_ns || e.indexed_at < vocab_created
                                }
                            }
                        };
                        !stale
                            || reindex(
                                    &state_bg,
                                    params,
                                    cfg,
                                    &f.rel,
                                    &f.abs,
                                    f.mtime_ns,
                                    &norm_mirror_nanos_bg,
                                    &signature_nanos_bg,
                                )
                                .is_some()
                    })
                    .collect();
                prune_deleted(&state_bg, &doc_root_bg, &prefix_bg);
                let keys: Vec<u32> = {
                    let v = state_bg.vocab.read().unwrap();
                    query_trigrams(&query_norm_bg)
                        .iter()
                        .filter_map(|tg| v.lookup(tg))
                        .collect()
                };
                let qmask = QueryMask::new(params, keys).ok()?;
                let t = (cfg.min_match_ratio * qmask.n_keys as f64).ceil() as u32;
                let t_cells = qmask.corrected_threshold(t.max(1));
                let candidates: Vec<Candidate> = visited
                    .into_par_iter()
                    .filter(|f| {
                        state_bg
                            .index
                            .read()
                            .unwrap()
                            .get(&f.rel)
                            .map(|e| matches_at_least(&e.mask, &qmask, t_cells))
                            .unwrap_or(false)
                    })
                    .map(|f| Candidate {
                        mirror_path: state_bg.mirror_dir.join(&f.rel),
                        abs_path: f.abs,
                        rel_path: f.rel,
                    })
                    .collect();
                Some((candidates, traversal_ms))
            })
            .await
            .unwrap_or(None);
        let Some((candidates, traversal_ms)) = indexing else {
            status.skipped = true;
            return status;
        };
        let candidates_after_signature_filter = candidates.len();
        let search_nanos = Arc::new(AtomicU64::new(0));
        let needle = Arc::new(needle);
        let mut queue: VecDeque<Candidate> = candidates.into();
        let start = Instant::now();
        let deadline = start + MAX_RUNTIME;
        let start_cutoff = start
            + Duration::from_secs_f64(MAX_RUNTIME.as_secs_f64() * START_CUTOFF_RATIO);
        let mut pending = FuturesUnordered::new();
        let mut results: Vec<(String, Vec<(usize, String)>)> = Vec::new();
        let mut aborted = false;
        loop {
            while Instant::now() < start_cutoff {
                let Some(c) = queue.pop_front() else { break };
                let cpu = ctx.cpu.clone();
                let needle = Arc::clone(&needle);
                let rel = c.rel_path;
                let abs = c.abs_path;
                let mirror = c.mirror_path;
                let search_nanos = Arc::clone(&search_nanos);
                pending
                    .push(async move {
                        let t0 = Instant::now();
                        let hits = cpu
                            .spawn(move || search_file(&mirror, &abs, &needle))
                            .await
                            .unwrap_or_default();
                        search_nanos
                            .fetch_add(
                                t0.elapsed().as_nanos() as u64,
                                Relaxed,
                            );
                        (rel, hits)
                    });
            }
            if pending.is_empty() {
                break;
            }
            let now = Instant::now();
            if now >= deadline {
                aborted = true;
                break;
            }
            select! {
                maybe = pending.next() => { if let Some(res) = maybe { results.push(res);
                } } _ = tokio::time::sleep(deadline - now) => { aborted = true; break; }
            }
        }
        results.sort_by(|a, b| a.0.cmp(&b.0));
        for (rel, hits) in results {
            if hits.is_empty() {
                continue;
            }
            let mut lines: BTreeMap<usize, String> = BTreeMap::new();
            for (ln, text) in hits {
                lines.entry(ln).or_insert(text);
            }
            let mut lines_obj = Map::new();
            for (ln, text) in lines {
                lines_obj
                    .insert(ln.to_string(), JsonString(truncate_line_middle(&text)));
            }
            let mut fields = Map::new();
            fields.insert("File".into(), JsonString(rel));
            fields.insert("Lines".into(), Object(lines_obj));
            result_set.add(ResultEntry::new(None, fields));
            status.contributions += 1;
        }
        status.ran = true;
        status.aborted = aborted;
        status.detail.insert("root".into(), json!(search_root.display().to_string()));
        let cache_delta = self.cache.stats().delta(&cache_stats_before);
        status.detail.insert("dir_cache_misses".into(), json!(cache_delta.misses));
        status
            .detail
            .insert("dir_cache_update_ms".into(), json!(cache_delta.update_ms()));
        status.detail.insert("traversal_ms".into(), json!(traversal_ms));
        status
            .detail
            .insert(
                "normalize_mirror_ms".into(),
                json!(norm_mirror_nanos.load(Relaxed) as f64 / 1_000_000.0),
            );
        status
            .detail
            .insert(
                "signature_ms".into(),
                json!(signature_nanos.load(Relaxed) as f64 / 1_000_000.0),
            );
        status
            .detail
            .insert(
                "candidates_after_signature_filter".into(),
                json!(candidates_after_signature_filter),
            );
        status
            .detail
            .insert("files_searched".into(), json!(candidates_after_signature_filter));
        status
            .detail
            .insert(
                "search_ms".into(),
                json!(search_nanos.load(Relaxed) as f64 / 1_000_000.0),
            );
        status
    }
}
#[cfg(test)]
#[path = "test/layer.rs"]
mod tests;
