use std::fs::{
    copy, create_dir, metadata, read, read_to_string, remove_file, write, File,
};
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;
use resident::ChunkingConfig;
use resident::DeviceSelection::CpuOnly;
use tempfile::{tempdir, TempDir};
use crate::core::engine::Engine;
use crate::core::engine::ExecutionMode::Sequential;
use crate::core::persistence::PersistenceManager;
use crate::core::registry::LayerRegistry;
use crate::layers::merge_layer::MergeLayer;
use crate::layers::resident::backend::Delta;
use crate::layers::trigram::TrigramLayer;
use super::*;
#[derive(Default)]
struct Fake {
    updates: Mutex<Vec<(PathBuf, Option<Delta>)>>,
    fail: AtomicBool,
}
impl Backend for Fake {
    type Index = String;
    fn open(&self, path: &Path) -> Result<String> {
        let text = read_to_string(path)?;
        ensure!(text != "corrupt", "invalid artifact");
        Ok(text)
    }
    fn publish(
        &self,
        mirror: &Path,
        parquet: &Path,
        delta: Option<&Delta>,
    ) -> Result<bool> {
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
        copy(mirror, parquet)?;
        Ok(true)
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
                || Ok(self.backend.clone()),
            )
            .unwrap()
    }
    fn index(&self, rel: &str) -> PathBuf {
        self.root.path().join(".resident/mirror").join(rel).join(".index.parquet")
    }
    fn rewrite(&self, rel: &str, text: &[u8]) {
        let path = self.root.path().join(rel);
        let modified = metadata(&path).unwrap().modified().unwrap();
        write(&path, text).unwrap();
        File::open(&path)
            .unwrap()
            .set_modified(modified + Duration::from_secs(2))
            .unwrap();
        self.cache.expire(path.parent().unwrap());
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
        || panic!("empty view"),
    );
    let outcome = outcome.unwrap();
    assert!(outcome.results.is_empty());
    assert_eq!(outcome.detail["indexes_used"], 0);
    fixture.query.set("directory", json!(".."));
    assert!(search_scope(& fixture.query).is_err());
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
    let layer = Arc::new(layer);
    let mut registry = LayerRegistry::new();
    registry.register(layer.clone()).unwrap();
    registry.register(Arc::new(TrigramLayer::new())).unwrap();
    registry.register(Arc::new(MergeLayer::new())).unwrap();
    let persistence = PersistenceManager::new(Some(root.path())).unwrap();
    let engine = Engine::new(registry, persistence, Sequential);
    let mut query = Query::new();
    query.set_document_root(&content);
    query.set("query", json!("CaféCamel"));
    let (lexical, _) = engine.run_query(query.clone()).await.unwrap();
    assert!(lexical.entries() [0].get("ResidentScore").is_none());
    query.set("semanticQuery", json!("What evidence is available?"));
    let (first, statuses) = engine.run_query(query.clone()).await.unwrap();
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
    layer.cache.expire(&content);
    let indexer = layer.indexer.lock().unwrap().as_ref().unwrap().clone();
    query.set("precision", json!("64"));
    let (updated, statuses) = engine.run_query(query).await.unwrap();
    assert!(Arc::ptr_eq(& indexer, layer.indexer.lock().unwrap().as_ref().unwrap()));
    let status = statuses.iter().find(|status| status.layer_id == "resident").unwrap();
    assert_eq!(status.detail.get("indexes_refreshed"), Some(& json!(1)), "{status:?}");
    assert_eq!(
        updated.entries() [0].get("Lines").unwrap(), json!({ "1" : "CaféCamel", "2" :
        "Changed evidence" })
    );
}
