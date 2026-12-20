use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt::Arguments;
use std::path::{Path, PathBuf, MAIN_SEPARATOR};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use anyhow::{anyhow, ensure, Context, Result};
use async_trait::async_trait;
use futures::executor::block_on;
use futures::future::LocalBoxFuture;
use futures::stream::{FuturesUnordered, StreamExt};
use futures::FutureExt;
use resident::DeviceSelection::Dual;
use resident::{
    ChunkingConfig, FileIndexConfig, Resident, LineHit, Precision, TaskOptions,
};
use serde_json::Value::{Array, Null, Object};
use serde_json::{json, Map, Value};
use super::backend::{Backend, ResidentBackend, ResidentProgress, NORMALIZER_ID};
use super::mirror::Prepared::{NoText, Ready};
use super::mirror::Started::{Settled, Waiting};
use super::mirror::{read_normalized, read_original, Mirror, Prepared, Ticket};
use crate::core::layer::LayerStage::Generate;
use crate::core::layer::{Layer, LayerContext, LayerStage, LayerStatus};
use crate::core::persistence::LayerStorage;
use crate::core::query::Query;
use crate::core::result::{ResultEntry, ResultSet};
use crate::layers::corpus_files::{
    collect_files, visible_relative, FileEntry, MAX_FILE_SIZE,
};
use crate::layers::dir_cache::{DirCache, PathFilter};
use crate::layers::trigram::normalize::normalize;
const PROGRESS_INTERVAL: Duration = Duration::from_secs(5);
type RuntimeSlot<T> = Arc<Mutex<Option<Arc<T>>>>;
type RuntimeCache<T> = Mutex<BTreeMap<OsString, RuntimeSlot<T>>>;
/// Opt-in retrieval over a query-scoped view of per-source Resident indexes.
pub struct ResidentLayer {
    cache: Arc<DirCache>,
    config: FileIndexConfig,
    runtimes: Arc<RuntimeCache<Resident>>,
}
impl ResidentLayer {
    /// Constructs an unloaded layer. `config.model_dir` must be absolute; devices are fixed to dual.
    pub fn new(mut config: FileIndexConfig) -> Self {
        config.devices = Dual;
        Self {
            cache: Arc::new(DirCache::new(4096)),
            config,
            runtimes: Arc::default(),
        }
    }
    /// Overrides the model directory while keeping the default chunking and RAG's file size limit.
    pub fn for_model(model_dir: PathBuf) -> Self {
        Self::new(FileIndexConfig {
            model_dir,
            devices: Dual,
            chunking: ChunkingConfig::default(),
            max_file_bytes: MAX_FILE_SIZE,
            workers: None,
        })
    }
}
impl Default for ResidentLayer {
    fn default() -> Self {
        let model_dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../resident/model/multilingual-e5-small");
        Self::for_model(model_dir)
    }
}
#[async_trait]
impl Layer for ResidentLayer {
    fn id(&self) -> &str {
        "resident"
    }
    fn stage(&self) -> LayerStage {
        Generate
    }
    fn applies(&self, query: &Query) -> bool {
        query.has("semanticQuery")
    }
    async fn run(
        &self,
        query: &Query,
        result_set: &ResultSet,
        ctx: &LayerContext,
    ) -> LayerStatus {
        let mut status = LayerStatus::new(self.id(), self.stage());
        let Some(text) = query
            .get_str("semanticQuery")
            .filter(|text| !text.trim().is_empty()) else {
            status.skipped = true;
            return status;
        };
        let top_k = query.get_usize("maxResults").unwrap_or(50);
        let query = query.clone();
        let text = text.to_owned();
        let cache = ctx.directory_cache(&self.cache);
        let storage = Arc::clone(&ctx.storage);
        let runtimes = Arc::clone(&self.runtimes);
        let mut config = self.config.clone();
        if let Some(model_dir) = &ctx.options.resident_model {
            config.model_dir.clone_from(model_dir);
        }
        let progress = ctx.options.progress.clone();
        let mut options = TaskOptions::default();
        match query.precision() {
            Ok(Some(level)) => options.precision = Precision::new(level),
            Ok(None) => {}
            Err(error) => {
                status.skipped = true;
                status.detail.insert("error".into(), json!(error.to_string()));
                return status;
            }
        }
        let result = ctx
            .cpu
            .spawn(move || {
                retrieve(
                    &query,
                    &cache,
                    &storage,
                    &text,
                    top_k,
                    |message| {
                        if let Some(report) = &progress {
                            report(message);
                        }
                    },
                    || {
                        ensure!(
                            config.model_dir.is_absolute(),
                            "Resident model path must be absolute"
                        );
                        let model_dir = config.model_dir.clone();
                        let (resident, state) = runtime_for(
                            &runtimes,
                            &model_dir,
                            || {
                                Ok(Resident::open_files(config, NORMALIZER_ID, normalize)?)
                            },
                        )?;
                        if let Some(report) = &progress {
                            report(format_args!("Resident: runtime={state}"));
                        }
                        Ok(
                            Arc::new(ResidentBackend {
                                resident,
                                options,
                                search_progress: progress.clone(),
                                progress: progress
                                    .clone()
                                    .map(|report| {
                                        Arc::new(embedding_progress(report))
                                            as Arc<dyn Fn(usize) + Send + Sync>
                                    }),
                            }),
                        )
                    },
                )
            })
            .await;
        status.ran = true;
        match result {
            Ok(Ok(run)) => {
                for fields in run.results {
                    result_set.add(ResultEntry::new(None, fields));
                    status.contributions += 1;
                }
                status.detail = run.detail;
            }
            Ok(Err(error)) | Err(error) => {
                status.detail.insert("error".into(), json!(format!("{error:#}")));
            }
        }
        status
    }
}
fn runtime_for<T>(
    runtimes: &RuntimeCache<T>,
    model_dir: &Path,
    open: impl FnOnce() -> Result<T>,
) -> Result<(Arc<T>, &'static str)> {
    let slot = runtimes
        .lock()
        .map_err(|_| anyhow!("Resident runtime cache lock poisoned"))?
        .entry(model_dir.as_os_str().to_owned())
        .or_default()
        .clone();
    let mut resident = slot
        .lock()
        .map_err(|_| anyhow!("Resident initialization lock poisoned"))?;
    if let Some(resident) = resident.as_ref() {
        return Ok((Arc::clone(resident), "reused"));
    }
    let opened = Arc::new(open()?);
    *resident = Some(Arc::clone(&opened));
    Ok((opened, "initialized"))
}
fn embedding_progress(report: ResidentProgress) -> impl Fn(usize) + Send + Sync {
    let state = Mutex::new((0, None::<Instant>));
    move |batch_size| {
        if let Ok(mut state) = state.lock() {
            state.0 += batch_size;
            if state.1.is_none_or(|last| last.elapsed() >= PROGRESS_INTERVAL) {
                report(format_args!("Resident: chunks_embedded_total={}", state.0));
                state.1 = Some(Instant::now());
            }
        }
    }
}
struct Retrieval {
    results: Vec<Map<String, Value>>,
    detail: Map<String, Value>,
}
fn retrieve<B: Backend>(
    query: &Query,
    cache: &DirCache,
    storage: &LayerStorage,
    text: &str,
    top_k: usize,
    mut report: impl FnMut(Arguments<'_>),
    open_backend: impl FnOnce() -> Result<Arc<B>>,
) -> Result<Retrieval> {
    let started = Instant::now();
    report(format_args!("Resident: discovering files"));
    let (root, scope, prefix) = search_scope(query)?;
    let filter = PathFilter::new(
        &patterns(query, "include")?,
        &patterns(query, "exclude")?,
    )?;
    let mut candidates = collect_files(cache, &query.directory(), &prefix);
    for file in &mut candidates {
        file.abs = root.join(&file.rel);
    }
    candidates
        .retain(|file| {
            file.size <= MAX_FILE_SIZE
                && filter
                    .keep(
                        file
                            .abs
                            .file_name()
                            .and_then(|name| name.to_str())
                            .unwrap_or_default(),
                        &file.rel,
                        &file.abs.to_string_lossy(),
                    )
        });
    candidates.sort_unstable_by(|a, b| a.rel.cmp(&b.rel));
    let files_total = candidates.len();
    report(format_args!("Resident: selected files={files_total}"));
    let mut detail = Map::new();
    detail.insert("root".into(), json!(scope));
    detail.insert("files_selected".into(), json!(candidates.len()));
    let mut results = Vec::new();
    let mut tally = Tally::new();
    let open_started = Instant::now();
    let backend = if candidates.is_empty() || top_k == 0 {
        None
    } else {
        report(format_args!("Resident: opening indexer"));
        match open_backend() {
            Ok(backend) => Some(backend),
            Err(error) => {
                tally.unavailable = files_total;
                report(format_args!("Resident: could not open indexer: {error:#}"));
                detail
                    .insert(
                        "error".into(),
                        json!(format!("opening Resident: {error:#}")),
                    );
                None
            }
        }
    };
    let lock_started = Instant::now();
    let (mirror_dir, prepare_started, prune_started) = {
        let mirror = Mirror::lock(storage, &root)?;
        let prepare_started = Instant::now();
        if let Some(backend) = &backend {
            report(format_args!("Resident: preparing indexes files={files_total}"));
            let backend = backend.as_ref();
            let mut last_report = Instant::now();
            let mut processed = 0;
            let mut waiting = FuturesUnordered::new();
            let mut files = candidates.into_iter();
            loop {
                let (file, prepared) = if let Some(done) = waiting
                    .next()
                    .now_or_never()
                    .flatten()
                {
                    settle(&mirror, backend, done)
                } else if let Some(file) = files.next() {
                    match mirror.start(&file, backend) {
                        Ok(Waiting(pending, ticket)) => {
                            waiting.push(track(file, ticket, backend.complete(pending)));
                            continue;
                        }
                        Ok(Settled(prepared)) => (file, Ok(prepared)),
                        Err(error) => (file, Err(error)),
                    }
                } else if let Some(done) = block_on(waiting.next()) {
                    settle(&mirror, backend, done)
                } else {
                    break;
                };
                tally.record(file, prepared);
                processed += 1;
                if processed == files_total || last_report.elapsed() >= PROGRESS_INTERVAL
                {
                    report(
                        format_args!(
                            "Resident: files_processed={processed}/{files_total} indexes_refreshed={} unavailable={}",
                            tally.refreshed, tally.unavailable
                        ),
                    );
                    last_report = Instant::now();
                }
            }
        }
        let prune_started = Instant::now();
        if let Err(error) = mirror.prune(Path::new(&prefix)) {
            diagnose(&mut tally.diagnostics, format!("{error:#}"));
        }
        (mirror.directory().to_owned(), prepare_started, prune_started)
    };
    let prune_finished = Instant::now();
    let Tally { selected, indexes, refreshed, unavailable, no_text, mut diagnostics } = tally;
    if unavailable > 0 && selected.is_empty() && no_text == 0 {
        detail
            .entry("error")
            .or_insert_with(|| json!("no selected file index was available"));
    }
    detail.insert("indexes_used".into(), json!(selected.len()));
    detail.insert("indexes_refreshed".into(), json!(refreshed));
    detail.insert("indexes_unavailable".into(), json!(unavailable));
    detail.insert("files_without_text".into(), json!(no_text));
    let mut search_us = 0;
    let mut original_lines_us = 0;
    if let Some(backend) = backend.filter(|_| !indexes.is_empty()) {
        report(format_args!("Resident: searching indexes={}", indexes.len()));
        let search_started = Instant::now();
        let hits = backend.search(indexes, text, top_k);
        search_us = search_started.elapsed().as_micros();
        match hits {
            Ok(hits) => {
                let lines_started = Instant::now();
                results = original_lines(&mirror_dir, &selected, hits, &mut diagnostics);
                original_lines_us = lines_started.elapsed().as_micros();
            }
            Err(error) => {
                detail
                    .insert(
                        "error".into(),
                        json!(format!("Resident search: {error:#}")),
                    );
            }
        }
    }
    if !diagnostics.is_empty() {
        detail.insert("diagnostics".into(), json!(diagnostics));
    }
    let finished = Instant::now();
    report(
        format_args!(
            "Resident timings: total_us={} discover_us={} open_indexer_us={} mirror_lock_us={} prepare_indexes_us={} prune_us={} search_us={search_us} original_lines_us={original_lines_us} files_selected={files_total} indexes_used={} indexes_refreshed={refreshed} indexes_unavailable={unavailable}",
            finished.duration_since(started).as_micros(), open_started
            .duration_since(started).as_micros(), lock_started
            .duration_since(open_started).as_micros(), prepare_started
            .duration_since(lock_started).as_micros(), prune_started
            .duration_since(prepare_started).as_micros(), prune_finished
            .duration_since(prune_started).as_micros(), selected.len()
        ),
    );
    report(format_args!("Resident: finished results={}", results.len()));
    Ok(Retrieval { results, detail })
}
type Completed = (FileEntry, Ticket, Result<bool>);
fn track(
    file: FileEntry,
    ticket: Ticket,
    done: LocalBoxFuture<'static, Result<bool>>,
) -> LocalBoxFuture<'static, Completed> {
    Box::pin(async move {
        let published = done.await;
        (file, ticket, published)
    })
}
fn settle<B: Backend>(
    mirror: &Mirror<'_>,
    backend: &B,
    (file, ticket, published): Completed,
) -> (FileEntry, Result<Prepared<B::Index>>) {
    let prepared = published
        .and_then(|published| mirror.finish(ticket, published, backend));
    (file, prepared)
}
struct Tally<I> {
    selected: Vec<FileEntry>,
    indexes: Vec<I>,
    refreshed: usize,
    unavailable: usize,
    no_text: usize,
    diagnostics: Vec<String>,
}
impl<I> Tally<I> {
    fn new() -> Self {
        Self {
            selected: Vec::new(),
            indexes: Vec::new(),
            refreshed: 0,
            unavailable: 0,
            no_text: 0,
            diagnostics: Vec::new(),
        }
    }
    fn record(&mut self, file: FileEntry, prepared: Result<Prepared<I>>) {
        match prepared {
            Ok(NoText) => self.no_text += 1,
            Ok(Ready { index, refreshed }) => {
                self.refreshed += usize::from(refreshed);
                self.selected.push(file);
                self.indexes.push(index);
            }
            Err(error) => {
                self.unavailable += 1;
                diagnose(&mut self.diagnostics, format!("{}: {error:#}", file.rel));
            }
        }
    }
}
fn search_scope(query: &Query) -> Result<(PathBuf, PathBuf, String)> {
    let root = query.document_root().canonicalize().context("resolving document root")?;
    let scope = query.directory().canonicalize().context("resolving query directory")?;
    let prefix = scope
        .strip_prefix(&root)
        .context("query directory is outside the document root")?;
    ensure!(
        scope.is_dir() && visible_relative(prefix),
        "query directory is not a visible corpus directory"
    );
    let prefix = prefix
        .to_str()
        .context("query scope is not UTF-8")?
        .replace(MAIN_SEPARATOR, "/");
    Ok((root, scope, prefix))
}
fn patterns(query: &Query, field: &str) -> Result<Vec<String>> {
    let mut patterns = Vec::new();
    let mut add = |value: &Value| -> Result<()> {
        let text = value
            .as_str()
            .ok_or_else(|| anyhow!("{field} must contain glob strings"))?;
        patterns
            .extend(
                text
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
            );
        Ok(())
    };
    match query.get(field) {
        None | Some(Null) => {}
        Some(Array(values)) => {
            for value in values {
                add(value)?;
            }
        }
        Some(value) => add(value)?,
    }
    Ok(patterns)
}
fn original_lines(
    mirror_dir: &Path,
    files: &[FileEntry],
    hits: Vec<LineHit>,
    diagnostics: &mut Vec<String>,
) -> Vec<Map<String, Value>> {
    let mut by_file = BTreeMap::<usize, Vec<LineHit>>::new();
    for hit in hits {
        if hit.source < files.len() {
            by_file.entry(hit.source).or_default().push(hit);
        } else {
            diagnose(diagnostics, "Resident returned an unknown file ordinal".into());
        }
    }
    let mut results = Vec::new();
    for (ordinal, hits) in by_file {
        let file = &files[ordinal];
        let mirror = match read_normalized(mirror_dir, &file.rel) {
            Ok(text) => text,
            Err(error) => {
                diagnose(
                    diagnostics,
                    format!("reading indexed mirror {}: {error:#}", file.rel),
                );
                continue;
            }
        };
        let normalized: Vec<_> = mirror.split('\n').collect();
        let text = match read_original(&file.abs) {
            Ok(text) => text,
            Err(error) => {
                diagnose(
                    diagnostics,
                    format!("reading original {}: {error:#}", file.rel),
                );
                continue;
            }
        };
        let lines: Vec<_> = text.lines().collect();
        let mut evidence = Map::new();
        let mut score: Option<f32> = None;
        for hit in hits {
            let range = hit.line_range;
            if range.start == 0 || range.is_empty() || range.end > lines.len() + 1 {
                diagnose(
                    diagnostics,
                    format!("{}: unavailable original lines {range:?}", file.rel),
                );
                continue;
            }
            if range.end > normalized.len() + 1 {
                diagnose(
                    diagnostics,
                    format!("{}: unavailable indexed mirror lines {range:?}", file.rel),
                );
                continue;
            }
            for number in range {
                let line = lines[number - 1];
                if normalized[number - 1].is_empty() || line.trim().is_empty() {
                    continue;
                }
                evidence.entry(number.to_string()).or_insert_with(|| json!(line));
            }
            if hit.score.is_finite() {
                score = Some(score.map_or(hit.score, |score| score.max(hit.score)));
            }
        }
        if !evidence.is_empty() {
            let mut fields = Map::new();
            fields.insert("File".into(), json!(file.rel));
            fields.insert("Lines".into(), Object(evidence));
            if let Some(score) = score {
                fields.insert("ResidentScore".into(), json!(score));
            }
            results.push(fields);
        }
    }
    results
}
fn diagnose(diagnostics: &mut Vec<String>, message: String) {
    if diagnostics.len() < 16 {
        diagnostics.push(message);
    }
}
#[cfg(test)]
#[path = "test/layer.rs"]
mod tests;
