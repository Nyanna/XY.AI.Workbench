use std::fs::{
    copy, create_dir, metadata, read, read_to_string, remove_file, write, File,
};
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::sync::atomic::Ordering::SeqCst;
use std::task::Poll::{Pending as NotReady, Ready as Resolved};
use futures::future::{poll_fn, LocalBoxFuture};
use futures::FutureExt;
use std::sync::atomic::Ordering::Relaxed;
use std::sync::Mutex;
use std::time::Duration;
use resident::ChunkingConfig;
use resident::DeviceSelection::CpuOnly;
use tempfile::{tempdir, TempDir};
use crate::core::engine::Engine;
use crate::core::engine::ExecutionMode::Sequential;
use crate::core::layer::QueryOptions;
use crate::core::persistence::PersistenceManager;
use crate::core::registry::LayerRegistry;
use crate::layers::merge_layer::MergeLayer;
use crate::layers::resident::backend::Delta;
use crate::layers::resident::backend::Submitted;
use crate::layers::resident::backend::Submitted::{Enqueued, Finished};
use crate::layers::trigram::TrigramLayer;
use super::*;
#[derive(Default)]
struct Fake {
    updates: Mutex<Vec<(PathBuf, Option<Delta>)>>,
    fail: AtomicBool,
    deferred: AtomicBool,
    shared: Arc<Deferred>,
}
#[derive(Default)]
struct Deferred {
    expect: AtomicUsize,
    submitted: AtomicUsize,
    completed: AtomicUsize,
    events: Mutex<Vec<String>>,
}
impl Backend for Fake {
    type Index = String;
    type Pending = (usize, PathBuf, PathBuf);
    fn open(&self, path: &Path) -> Result<String> {
        let text = read_to_string(path)?;
        ensure!(text != "corrupt", "invalid artifact");
        Ok(text)
    }
    fn submit(
        &self,
        mirror: &Path,
        parquet: &Path,
        delta: Option<&Delta>,
    ) -> Result<Submitted<(usize, PathBuf, PathBuf)>> {
        self.updates
            .lock()
            .unwrap()
            .push((
                parquet.to_owned(),
                delta
                    .map(|d| Delta {
                        remove: d.remove.clone(),
                        add: d.add.clone(),
                    }),
            ));
        ensure!(! self.fail.load(Relaxed), "injected Parquet write failure");
        if self.deferred.load(Relaxed) {
            let ordinal = self.shared.submitted.fetch_add(1, SeqCst);
            self.shared.events.lock().unwrap().push(format!("submit {ordinal}"));
            return Ok(Enqueued((ordinal, mirror.to_owned(), parquet.to_owned())));
        }
        copy(mirror, parquet)?;
        Ok(Finished(true))
    }
    fn complete(
        &self,
        pending: (usize, PathBuf, PathBuf),
    ) -> LocalBoxFuture<'static, Result<bool>> {
        let (ordinal, mirror, parquet) = pending;
        let shared = Arc::clone(&self.shared);
        poll_fn(move |cx| {
                let expect = shared.expect.load(SeqCst);
                let in_turn = shared.submitted.load(SeqCst) >= expect
                    && shared.completed.load(SeqCst) == expect - 1 - ordinal;
                if !in_turn {
                    cx.waker().wake_by_ref();
                    return NotReady;
                }
                shared.completed.fetch_add(1, SeqCst);
                shared.events.lock().unwrap().push(format!("complete {ordinal}"));
                Resolved(copy(&mirror, &parquet).map(|_| true).map_err(Into::into))
            })
            .boxed_local()
    }
    fn search(
        &self,
        indexes: Vec<String>,
        query: &str,
        top_k: usize,
    ) -> Result<Vec<LineHit>> {
        let needle = normalize(query);
        let needle = needle.as_str();
        Ok(
            indexes
                .iter()
                .enumerate()
                .flat_map(|(source, text)| {
                    text.lines()
                        .enumerate()
                        .filter(move |(_, line)| line.contains(needle))
                        .flat_map(move |(line, _)| {
                            [
                                LineHit {
                                    source,
                                    line_range: line + 1..line + 2,
                                    score: 0.75,
                                },
                                LineHit {
                                    source,
                                    line_range: line + 1..line + 2,
                                    score: 0.5,
                                },
                            ]
                        })
                })
                .take(top_k)
                .collect(),
        )
    }
}
struct Fixture {
    root: TempDir,
    query: Query,
    cache: DirCache,
    store: LayerStorage,
    backend: Arc<Fake>,
}
impl Fixture {
    fn new() -> Self {
        let root = tempdir().unwrap();
        let store = LayerStorage::open(
                "resident",
                &root.path().join(".records"),
                &root.path().join(".resident"),
            )
            .unwrap();
        let mut query = Query::new();
        query.set_document_root(root.path());
        Self {
            root,
            query,
            cache: DirCache::new(32),
            store,
            backend: Arc::default(),
        }
    }
    fn run(&self, text: &str) -> Retrieval {
        retrieve(
                &self.query,
                &self.cache,
                &self.store,
                text,
                20,
                |_| {},
                || Ok(self.backend.clone()),
            )
            .unwrap()
    }
    fn index(&self, rel: &str) -> PathBuf {
        self.root.path().join(".resident/mirror").join(rel).join(".index.parquet")
    }
    fn rewrite(&self, rel: &str, text: &[u8]) {
        let path = self.root.path().join(rel);
        let parent = path.parent().unwrap();
        let directory_mtime = metadata(parent).unwrap().modified().unwrap();
        let modified = metadata(&path).unwrap().modified().unwrap();
        write(&path, text).unwrap();
        File::open(&path)
            .unwrap()
            .set_modified(modified + Duration::from_secs(2))
            .unwrap();
        assert_eq!(metadata(parent).unwrap().modified().unwrap(), directory_mtime);
    }
}
#[test]
fn filters_before_indexing_and_groups_overlapping_hits_from_original_lines() {
    let mut fixture = Fixture::new();
    let root = fixture.root.path();
    create_dir(root.join("src")).unwrap();
    write(root.join("src/a"), "CaféCamel\nCaféCamel again\n").unwrap();
    write(root.join("src/a.parquet"), "CaféCamel").unwrap();
    write(root.join("src/.hidden"), "CaféCamel").unwrap();
    write(root.join("outside"), "CaféCamel").unwrap();
    fixture.query.set("directory", json!("src"));
    fixture.query.set("include", json!(["src/a"]));
    let run = fixture.run("CaféCamel");
    assert_eq!(run.results.len(), 1);
    assert_eq!(run.results[0] ["File"], "src/a");
    assert_eq!(
        run.results[0] ["Lines"], json!({ "1" : "CaféCamel", "2" : "CaféCamel again" })
    );
    assert_eq!(run.results[0] ["ResidentScore"], 0.75);
    assert_eq!(run.detail["indexes_refreshed"], 1);
    assert!(! fixture.index("outside").exists());
    assert!(! fixture.index("src/.hidden").exists());
    assert!(! fixture.index("src/a.parquet").exists());
    fixture.query.set("include", json!("src/a.parquet"));
    assert_eq!(fixture.run("CaféCamel").results[0] ["File"], "src/a.parquet");
    assert!(fixture.index("src/a").is_file());
    assert!(fixture.index("src/a.parquet").is_file());
    assert_eq!(fixture.run("unmatched").detail["indexes_refreshed"], 0);
}
#[test]
fn omits_lines_with_empty_mirror_text_from_overlapping_hits() {
    let fixture = Fixture::new();
    let rel = "notes.md";
    let abs = fixture.root.path().join(rel);
    let text = "CaféCamel\r\n\r\n \t\r\n---\r\n...\r\n## Straße\r\n---";
    write(&abs, text).unwrap();
    assert_eq!(fixture.run("CaféCamel").detail["indexes_used"], 1);
    fixture.rewrite(rel, text.replacen("---", "Added after indexing", 1).as_bytes());
    let mirror_dir = fixture.store.path_for("mirror").unwrap();
    let files = [
        FileEntry {
            rel: rel.into(),
            abs,
            mtime_ns: 0,
            size: text.len() as u64,
        },
    ];
    let hit = |line_range, score| LineHit {
        source: 0,
        line_range,
        score,
    };
    let mut diagnostics = Vec::new();
    let results = original_lines(
        &mirror_dir,
        &files,
        vec![hit(1..6, 0.5), hit(3..8, 0.75)],
        &mut diagnostics,
    );
    assert_eq!(results.len(), 1);
    assert_eq!(results[0] ["Lines"], json!({ "1" : "CaféCamel", "6" : "## Straße" }));
    assert_eq!(results[0] ["ResidentScore"], 0.75);
    assert!(
        original_lines(& mirror_dir, & files, vec![hit(2..6, 1.0)], & mut diagnostics)
        .is_empty()
    );
    assert!(diagnostics.is_empty());
}
#[test]
fn failed_publication_excludes_stale_rows_and_forces_full_rebuild_on_retry() {
    let fixture = Fixture::new();
    write(fixture.root.path().join("a"), "old\nuntouched\n").unwrap();
    assert_eq!(fixture.run("old").results.len(), 1);
    let index = fixture.index("a");
    let before = read(&index).unwrap();
    fixture.rewrite("a", b"new\nuntouched\n");
    fixture.backend.fail.store(true, Relaxed);
    let failed = fixture.run("old");
    assert!(failed.results.is_empty());
    assert_eq!(failed.detail["indexes_unavailable"], 1);
    assert_eq!(read(& index).unwrap(), before);
    let mirror = index.with_file_name(".text");
    assert_eq!(read_to_string(& mirror).unwrap(), "new\nuntouched\n");
    let advanced = metadata(&index).unwrap().modified().unwrap()
        + Duration::from_secs(2);
    File::open(&mirror).unwrap().set_modified(advanced).unwrap();
    fixture.backend.fail.store(false, Relaxed);
    assert_eq!(fixture.run("new").results.len(), 1);
    let updates = fixture.backend.updates.lock().unwrap();
    assert_eq!(updates.len(), 3);
    assert_eq!(updates[1].1, Some(Delta { remove : vec![1..2], add : vec![1..2] }));
    assert_eq!(updates[2].1, None);
    assert!(updates.iter().all(| (path, _) | * path == index));
}
#[test]
fn enqueues_every_file_before_collecting_and_accepts_any_completion_order() {
    let fixture = Fixture::new();
    for name in ["a", "b", "c"] {
        write(fixture.root.path().join(name), format!("{name} line\n")).unwrap();
    }
    fixture.backend.deferred.store(true, Relaxed);
    fixture.backend.shared.expect.store(3, SeqCst);
    let outcome = fixture.run("line");
    assert_eq!(outcome.detail["indexes_used"], 3);
    assert_eq!(outcome.detail["indexes_refreshed"], 3);
    assert_eq!(outcome.detail["indexes_unavailable"], 0);
    let events = fixture.backend.shared.events.lock().unwrap().clone();
    assert_eq!(
        events, ["submit 0", "submit 1", "submit 2", "complete 2", "complete 1",
        "complete 0"]
    );
    let mut files: Vec<_> = outcome
        .results
        .iter()
        .map(|fields| fields["File"].as_str().unwrap().to_owned())
        .collect();
    files.sort();
    assert_eq!(files, ["a", "b", "c"]);
}
#[test]
fn rebuilds_missing_and_corrupt_indexes_and_prunes_only_deleted_files() {
    let fixture = Fixture::new();
    write(fixture.root.path().join("a"), "Hello").unwrap();
    write(fixture.root.path().join("b"), "hello").unwrap();
    assert_eq!(fixture.run("hello").results.len(), 2);
    remove_file(fixture.index("a")).unwrap();
    write(fixture.index("b"), "corrupt").unwrap();
    assert_eq!(fixture.run("hello").detail["indexes_refreshed"], 2);
    fixture.rewrite("a", b"\0binary");
    remove_file(fixture.root.path().join("b")).unwrap();
    let run = fixture.run("hello");
    assert!(run.results.is_empty());
    assert_eq!(run.detail["files_without_text"], 1);
    assert!(! fixture.index("a").exists());
    assert!(! fixture.index("b").parent().unwrap().exists());
}
#[test]
fn does_not_initialize_backend_for_empty_view_and_rejects_outside_scope() {
    let mut fixture = Fixture::new();
    let outcome = retrieve::<
        Fake,
    >(
        &fixture.query,
        &fixture.cache,
        &fixture.store,
        "test",
        10,
        |_| {},
        || panic!("empty view"),
    );
    let outcome = outcome.unwrap();
    assert!(outcome.results.is_empty());
    assert_eq!(outcome.detail["indexes_used"], 0);
    fixture.query.set("directory", json!(".."));
    assert!(search_scope(& fixture.query).is_err());
}
#[test]
fn failed_runtime_initialization_is_retryable_and_models_are_isolated() {
    let cache = RuntimeCache::<u8>::default();
    let first = Path::new("/first");
    let second = Path::new("/second");
    assert!(runtime_for(& cache, first, || Err(anyhow!("failed"))).is_err());
    let (one, state) = runtime_for(&cache, first, || Ok(1)).unwrap();
    assert_eq!(state, "initialized");
    let (two, state) = runtime_for(&cache, second, || Ok(2)).unwrap();
    assert_eq!(state, "initialized");
    let (again, state) = runtime_for(
            &cache,
            first,
            || panic!("unexpected initialization"),
        )
        .unwrap();
    assert_eq!(state, "reused");
    assert!(Arc::ptr_eq(& one, & again));
    assert!(! Arc::ptr_eq(& one, & two));
}
#[tokio::test]
async fn cpu_layer_merges_with_trigram_and_reads_updated_original_lines() {
    let root = tempdir().unwrap();
    let content = root.path().join("content");
    create_dir(&content).unwrap();
    let document = content.join("document.txt");
    write(&document, "CaféCamel\nAdditional evidence\n").unwrap();
    let mut layer = ResidentLayer::new(FileIndexConfig {
        model_dir: Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../resident/model/multilingual-e5-small"),
        devices: CpuOnly,
        chunking: ChunkingConfig {
            max_tokens: 32,
            overlap_tokens: 0,
        },
        max_file_bytes: MAX_FILE_SIZE,
        workers: Some(2),
    });
    assert_eq!(layer.config.devices, Dual);
    layer.config.devices = CpuOnly;
    let messages = Arc::new(Mutex::new(Vec::new()));
    let progress = messages.clone();
    let layer = Arc::new(layer);
    let options = QueryOptions {
        progress: Some(
            Arc::new(move |message| {
                progress.lock().unwrap().push(message.to_string());
            }),
        ),
        ..QueryOptions::default()
    };
    let mut registry = LayerRegistry::new();
    registry.register(layer.clone()).unwrap();
    registry.register(Arc::new(TrigramLayer::new())).unwrap();
    registry.register(Arc::new(MergeLayer::new())).unwrap();
    let persistence = PersistenceManager::new(Some(root.path())).unwrap();
    let engine = Engine::new(registry, persistence, Sequential);
    let mut query = Query::new();
    query.set_document_root(&content);
    query.set("query", json!("CaféCamel"));
    let (lexical, _) = engine
        .run_query_with_options(query.clone(), &options)
        .await
        .unwrap();
    assert!(lexical.entries() [0].get("ResidentScore").is_none());
    assert!(messages.lock().unwrap().is_empty());
    query.set("semanticQuery", json!("What evidence is available?"));
    let (first, statuses) = engine
        .run_query_with_options(query.clone(), &options)
        .await
        .unwrap();
    {
        let messages = messages.lock().unwrap();
        let embedded = messages
            .iter()
            .position(|line| line.starts_with("Resident: chunks_embedded_total="))
            .unwrap();
        let prepared = messages
            .iter()
            .position(|line| line.starts_with("Resident: files_processed=1/1"))
            .unwrap();
        let finished = messages
            .iter()
            .position(|line| line == "Resident: finished results=1")
            .unwrap();
        assert!(embedded < prepared && prepared < finished);
    }
    let status = statuses.iter().find(|status| status.layer_id == "resident").unwrap();
    assert_eq!(status.detail.get("indexes_refreshed"), Some(& json!(1)), "{status:?}");
    assert_eq!(first.len(), 1);
    let entry = &first.entries()[0];
    assert!(entry.get("ResidentScore").is_some());
    assert_eq!(
        entry.get("Lines").unwrap(), json!({ "1" : "CaféCamel", "2" :
        "Additional evidence" })
    );
    let original = metadata(&document).unwrap().modified().unwrap();
    write(&document, "CaféCamel\nChanged evidence\n").unwrap();
    File::open(&document)
        .unwrap()
        .set_modified(original + Duration::from_secs(2))
        .unwrap();
    assert!(
        messages.lock().unwrap().iter().any(| line | line ==
        "Resident: runtime=initialized")
    );
    messages.lock().unwrap().clear();
    query.set("precision", json!("64"));
    let (updated, statuses) = engine
        .run_query_with_options(query, &options)
        .await
        .unwrap();
    assert!(
        messages.lock().unwrap().iter().any(| line | line == "Resident: runtime=reused")
    );
    let status = statuses.iter().find(|status| status.layer_id == "resident").unwrap();
    assert_eq!(status.detail.get("indexes_refreshed"), Some(& json!(1)), "{status:?}");
    assert_eq!(
        updated.entries() [0].get("Lines").unwrap(), json!({ "1" : "CaféCamel", "2" :
        "Changed evidence" })
    );
}
async fn semantic_results(
    engine: &Engine,
    query: &Query,
    options: &QueryOptions,
) -> (ResultSet, Map<String, Value>) {
    let (results, statuses) = engine
        .run_query_with_options(query.clone(), options)
        .await
        .unwrap();
    let detail = statuses
        .into_iter()
        .find(|status| status.layer_id == "resident")
        .unwrap()
        .detail;
    assert!(! detail.contains_key("error"), "{detail:?}");
    assert_eq!(detail["indexes_unavailable"], 0, "{detail:?}");
    (results, detail)
}
#[tokio::test]
async fn cpu_file_indexes_follow_corpus_changes_and_return_original_lines() {
    let root = tempdir().unwrap();
    let content = root.path().join("content");
    let left = content.join("left");
    let right = content.join("right");
    create_dir(&content).unwrap();
    create_dir(&left).unwrap();
    create_dir(&right).unwrap();
    let document = left.join("fruit.txt");
    let removed = left.join("spare.txt");
    let untouched = right.join("motor.txt");
    let mut lines = vec!["CaféCamel und Straße: reife Mango", "", "---"];
    lines.extend(["A ripe mango is a tropical fruit with sweet yellow flesh."; 12]);
    lines.push("Mango wächst in den Tropen");
    write(&document, lines.join("\r\n")).unwrap();
    write(&removed, "A spare fruit basket").unwrap();
    write(&untouched, "The crankshaft is made of steel").unwrap();
    let artifact = |rel: &str| {
        root.path()
            .join(".xyrag/layers/resident/mirror")
            .join(rel)
            .join(".index.parquet")
    };
    let fruit_index = artifact("left/fruit.txt");
    let spare_index = artifact("left/spare.txt");
    let motor_index = artifact("right/motor.txt");
    let snapshot = |path: &Path| {
        (metadata(path).unwrap().modified().unwrap(), read(path).unwrap())
    };
    let mut layer = ResidentLayer::new(FileIndexConfig {
        model_dir: Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../resident/model/multilingual-e5-small"),
        devices: CpuOnly,
        chunking: ChunkingConfig {
            max_tokens: 32,
            overlap_tokens: 0,
        },
        max_file_bytes: MAX_FILE_SIZE,
        workers: Some(2),
    });
    layer.config.devices = CpuOnly;
    let log = Arc::new(Mutex::new(Vec::new()));
    let messages = Arc::clone(&log);
    let report: ResidentProgress = Arc::new(move |message| {
        messages.lock().unwrap().push(message.to_string())
    });
    let layer = Arc::new(layer);
    let options = QueryOptions {
        progress: Some(report),
        ..QueryOptions::default()
    };
    let mut registry = LayerRegistry::new();
    registry.register(layer.clone()).unwrap();
    let engine = Engine::new(
        registry,
        PersistenceManager::new(Some(root.path())).unwrap(),
        Sequential,
    );
    let mut query = Query::new();
    query.set_document_root(&content);
    query.set("semanticQuery", json!("Mango als tropische Frucht"));
    let mut scoped = query.clone();
    scoped.set("directory", json!("left"));
    scoped.set("include", json!(["left/fruit.txt"]));
    scoped.set("semanticQuery", json!("CaféCamel Straße und Mango"));
    let (result, detail) = semantic_results(&engine, &scoped, &options).await;
    {
        let messages = log.lock().unwrap();
        let timings = messages
            .iter()
            .find_map(|line| line.strip_prefix("Resident search timings: "))
            .unwrap();
        let phases: Vec<_> = timings
            .split_whitespace()
            .map(|field| {
                let (phase, micros) = field.split_once('=').unwrap();
                assert!(micros.parse::< u128 > ().is_ok());
                phase
            })
            .collect();
        assert_eq!(
            phases, ["compose_view_us", "query_embedding_us", "search_init_us",
            "similarity_us", "decode_hits_us", "search_shutdown_us"]
        );
    }
    assert_eq!(detail["indexes_refreshed"], 1);
    assert!(fruit_index.is_file());
    assert!(! spare_index.exists() && ! motor_index.exists());
    let original = lines
        .iter()
        .enumerate()
        .filter(|(i, _)| !matches!(i, 1 | 2))
        .map(|(i, line)| ((i + 1).to_string(), json!(line)))
        .collect::<Map<_, _>>();
    assert_eq!(result.len(), 1);
    assert_eq!(result.entries() [0].get("File"), Some(json!("left/fruit.txt")));
    assert_eq!(result.entries() [0].get("Lines"), Some(Object(original)));
    let model = &layer.config.model_dir;
    let (indexer, state) = runtime_for(
            &layer.runtimes,
            model,
            || panic!("expected a cached runtime"),
        )
        .unwrap();
    assert_eq!(state, "reused");
    let old = indexer.open_file_index(&fruit_index).unwrap();
    let hits = |index| {
        indexer.search_file_index(index, "Mango", 50, TaskOptions::default()).unwrap()
    };
    let old_count = hits(&old).len();
    assert!(old_count > 1);
    let (result, detail) = semantic_results(&engine, &query, &options).await;
    assert_eq!(detail["indexes_refreshed"], 2);
    assert_eq!(detail["indexes_used"], 3);
    assert_eq!(result.len(), 3);
    let fruit_before = snapshot(&fruit_index);
    let spare_before = snapshot(&spare_index);
    let motor_before = snapshot(&motor_index);
    for request in [&query, &scoped] {
        let (_, detail) = semantic_results(&engine, request, &options).await;
        assert_eq!(detail["indexes_refreshed"], 0);
        assert_eq!(snapshot(& fruit_index), fruit_before);
        assert_eq!(snapshot(& spare_index), spare_before);
        assert_eq!(snapshot(& motor_index), motor_before);
    }
    let directory_mtime = metadata(&left).unwrap().modified().unwrap();
    let modified = metadata(&document).unwrap().modified().unwrap();
    write(&document, "Frische Mango aus Übersee").unwrap();
    File::open(&document)
        .unwrap()
        .set_modified(modified + Duration::from_secs(2))
        .unwrap();
    assert_eq!(metadata(& left).unwrap().modified().unwrap(), directory_mtime);
    let (result, detail) = semantic_results(&engine, &query, &options).await;
    assert_eq!(detail["indexes_refreshed"], 1);
    assert_ne!(snapshot(& fruit_index).1, fruit_before.1);
    assert_eq!(snapshot(& spare_index), spare_before);
    assert_eq!(snapshot(& motor_index), motor_before);
    let entries = result.entries();
    let fruit = entries
        .iter()
        .find(|entry| entry.get("File") == Some(json!("left/fruit.txt")))
        .unwrap();
    assert_eq!(fruit.get("Lines"), Some(json!({ "1" : "Frische Mango aus Übersee" })));
    let new = indexer.open_file_index(&fruit_index).unwrap();
    let new_hits = hits(&new);
    assert_eq!(new_hits.len(), 1);
    assert_eq!(new_hits[0].line_range, 1..2);
    assert_eq!(hits(& old).len(), old_count);
    remove_file(&removed).unwrap();
    let (result, detail) = semantic_results(&engine, &query, &options).await;
    assert_eq!(detail["indexes_refreshed"], 0);
    assert_eq!(detail["indexes_used"], 2);
    assert_eq!(result.len(), 2);
    assert!(
        result.entries().iter().all(| entry | entry.get("File") !=
        Some(json!("left/spare.txt")))
    );
    assert!(! spare_index.exists());
    assert_eq!(snapshot(& motor_index), motor_before);
}
