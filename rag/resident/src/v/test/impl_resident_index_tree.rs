use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::device_selection::DeviceSelection;
use crate::t::entry_id_for::entry_id_for;
use crate::t::resident_config::ResidentConfig;
use crate::t::resident_descriptor::resident_descriptor;
use crate::t::resident_error::ResidentError;
use crate::u::resident::Resident;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;
use tokenizers::Tokenizer;
use crate::t::op_class::OpClass;
use crate::a::embedding_mode::EmbeddingMode;
use crate::c::task_result::TaskResult;
use crate::t::decode_vector::decode_vector;
use crate::v::chunk_text::Chunker;
struct TempIngest(PathBuf);
impl TempIngest {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir()
            .join(
                format!(
                    "resident-ingest-{}-{}", std::process::id(), NEXT.fetch_add(1,
                    Ordering::Relaxed)
                ),
            );
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn config(&self) -> ResidentConfig {
        let model = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("model/multilingual-e5-small");
        let mut cfg = ResidentConfig::new(model, self.0.join("index"));
        cfg.devices = DeviceSelection::CpuOnly;
        cfg.workers = Some(2);
        cfg.indexes.push("docs".to_owned());
        cfg
    }
}
impl Drop for TempIngest {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
#[test]
fn ingests_multiple_batches_with_exact_meta_and_replaces_the_same_ids() {
    let tmp = TempIngest::new();
    let root = tmp.0.join("sources");
    fs::create_dir_all(root.join("nested")).unwrap();
    let line = "grün rot blau.\n";
    let documents = [("a.txt", "grün\n"), ("nested/b.txt", "blau\n")];
    for (name, text) in documents {
        fs::write(root.join(name), text).unwrap();
    }
    let lines = 131;
    fs::write(root.join("many.txt"), line.repeat(lines)).unwrap();
    fs::write(root.join("blank.txt"), "\n  \t").unwrap();
    fs::write(root.join("invalid.txt"), [0xff]).unwrap();
    let mut cfg = tmp.config();
    let descriptor = resident_descriptor(&cfg.model_dir).unwrap();
    let tokenizer = Tokenizer::from_file(cfg.model_dir.join(TOKENIZER_FILE_NAME))
        .unwrap();
    cfg.chunking.max_tokens = tokenizer
        .encode(format!("{}{line}grün", descriptor.passage_prefix), true)
        .unwrap()
        .len();
    cfg.chunking.overlap_tokens = 0;
    let resident = Resident::open(cfg.clone()).unwrap();
    let index = resident.core.store("docs").unwrap().index();
    let snapshot = cfg.index_dir.join("docs.parquet");
    for run in 1..=2 {
        let report = resident.index_tree("docs", &root).unwrap();
        assert_eq!(
            (report.files_seen, report.files_indexed, report.files_skipped), (5, 3, 2)
        );
        assert_eq!(report.chunks, lines + documents.len());
        assert_eq!(report.chunks, report.entries_written);
        assert_eq!(
            resident.stats().ops.iter().find(| (_, op, _) | * op == OpClass::Embedding)
            .unwrap().2, (run * report.chunks) as u64
        );
        assert!(resident.core.plans.len() == 0);
        assert_eq!(index.stamps().len(), report.entries_written);
        assert!(! snapshot.exists());
    }
    for (name, text) in documents.into_iter().chain([("many.txt", line)]) {
        let count = if name == "many.txt" { lines } else { 1 };
        let stat = fs::metadata(root.join(name)).unwrap();
        for chunk in 0..count {
            let id = entry_id_for("docs", name, chunk as u32);
            let row = index.read(id);
            assert!(! row.vector.is_empty());
            assert_eq!(
                ChunkMeta::decode(& row.meta).unwrap(), ChunkMeta { path : name
                .to_owned(), root : root.to_str().unwrap().to_owned(), byte_start :
                (chunk * text.len()) as u64, byte_end : ((chunk + 1) * text.len()) as
                u64, line_start : chunk as u32 + 1, line_end : chunk as u32 + 2, chunk :
                chunk as u32, file_len : stat.len(), mtime_secs : stat.modified()
                .unwrap().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64,
                mtime_nanos : Some(stat.modified().unwrap().duration_since(UNIX_EPOCH)
                .unwrap().subsec_nanos()), }
            );
        }
    }
    resident.save("docs").unwrap();
    assert!(snapshot.is_file());
    let stamps = index.stamps();
    drop(index);
    drop(resident);
    let reopened = Resident::open(cfg).unwrap();
    let index = reopened.core.store("docs").unwrap().index();
    assert_eq!(index.stamps().len(), stamps.len());
    let id = entry_id_for("docs", "nested/b.txt", 0);
    assert_eq!(ChunkMeta::decode(& index.read(id).meta).unwrap().path, "nested/b.txt");
}
#[test]
fn distinct_chunks_from_one_file_keep_their_vector_and_metadata() {
    let tmp = TempIngest::new();
    let root = tmp.0.join("sources");
    fs::create_dir(&root).unwrap();
    let lines = ["blue green red.\n", "cat dog mouse.\n"];
    let text = lines.concat();
    fs::write(root.join("a.txt"), &text).unwrap();
    let mut cfg = tmp.config();
    let descriptor = resident_descriptor(&cfg.model_dir).unwrap();
    let mut tokenizer = Tokenizer::from_file(cfg.model_dir.join(TOKENIZER_FILE_NAME))
        .unwrap();
    tokenizer.with_padding(None);
    tokenizer.with_truncation(None).unwrap();
    cfg.chunking.max_tokens = lines
        .iter()
        .map(|line| {
            tokenizer
                .encode(format!("{}{line}", descriptor.passage_prefix), true)
                .unwrap()
                .len()
        })
        .max()
        .unwrap();
    cfg.chunking.overlap_tokens = 0;
    let chunks = Chunker::with_prefix(
            &tokenizer,
            cfg.chunking,
            &descriptor.passage_prefix,
        )
        .unwrap()
        .split(&text)
        .unwrap();
    assert_eq!(chunks.len(), 2);
    let resident = Resident::open(cfg).unwrap();
    let report = resident.index_tree("docs", &root).unwrap();
    assert_eq!((report.chunks, report.entries_written), (2, 2));
    assert_eq!(
        resident.stats().ops.iter().find(| (_, op, _) | * op == OpClass::Embedding)
        .unwrap().2, 2
    );
    let refs: Vec<_> = chunks
        .iter()
        .map(|chunk| {
            let text = &text[chunk.byte_range.clone()];
            let TaskResult::Embeddings(mut rows) = resident
                .core
                .embed(vec![text.to_owned()], EmbeddingMode::Passage, None)
                .unwrap() else {
                panic!("expected a passage embedding");
            };
            rows.pop().unwrap()
        })
        .collect();
    let index = resident.core.store("docs").unwrap().index();
    assert_eq!(index.stamps().len(), 2);
    for (i, chunk) in chunks.iter().enumerate() {
        let row = index.read(entry_id_for("docs", "a.txt", i as u32));
        let meta = ChunkMeta::decode(&row.meta).unwrap();
        let range = &chunk.byte_range;
        assert_eq!(
            (meta.chunk, meta.byte_start, meta.byte_end), (i as u32, range.start as u64,
            range.end as u64)
        );
        let stored = decode_vector(index.dtype(), &row.vector).unwrap();
        let distance = |j: usize| {
            stored.iter().zip(&refs[j]).map(|(a, b)| (a - b).powi(2)).sum::<f32>()
        };
        assert!(distance(i) < 0.0001);
        assert!(distance(1 - i) > 0.01);
    }
}
#[test]
fn rejects_unknown_indexes_and_does_not_overwrite_foreign_entries() {
    let tmp = TempIngest::new();
    let root = tmp.0.join("sources");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("0.txt"), "valid preceding write").unwrap();
    fs::write(root.join("a.txt"), "some text").unwrap();
    let resident = Resident::open(tmp.config()).unwrap();
    assert!(
        matches!(resident.index_tree("unknown", & root), Err(ResidentError::Config(_)))
    );
    let store = &resident.core.store("docs").unwrap().store;
    let id = entry_id_for("docs", "a.txt", 0);
    let foreign = ChunkMeta {
        path: "b.txt".to_owned(),
        ..ChunkMeta::default()
    }
        .encode();
    store.upsert(id, &vec![0; resident.core.dimension * 2], &foreign).unwrap();
    let result = resident.index_tree("docs", &root);
    let index = resident.core.store("docs").unwrap().index();
    let preceding = index.read(entry_id_for("docs", "0.txt", 0));
    assert!(! preceding.vector.is_empty());
    assert_eq!(ChunkMeta::decode(& preceding.meta).unwrap().path, "0.txt");
    assert_eq!(resident.core.plans.len(), 0);
    assert!(
        matches!(& result, Err(ResidentError::Index(message)) if message
        .contains("collision")), "{result:?}"
    );
    assert_eq!(
        &* resident.core.store("docs").unwrap().index().read(id).meta, foreign.as_slice()
    );
}
#[test]
fn a_failed_batch_does_not_persist_the_overlay() {
    let tmp = TempIngest::new();
    let root = tmp.0.join("sources");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("a.txt"), "some text").unwrap();
    let config = tmp.config();
    let resident = Resident::open(config.clone()).unwrap();
    assert_eq!(resident.index_tree("docs", & root).unwrap().entries_written, 1);
    let index = resident.core.store("docs").unwrap().index();
    let before = index.stamps();
    resident.core.engine.shutdown().unwrap();
    fs::write(root.join("b.txt"), "more text").unwrap();
    let failure = resident.index_tree("docs", &root);
    assert!(
        matches!(& failure, Err(ResidentError::Task(message)) if message
        .contains("overlay")), "{failure:?}"
    );
    assert_eq!(index.stamps(), before);
    assert!(! config.index_dir.join("docs.parquet").exists());
}
