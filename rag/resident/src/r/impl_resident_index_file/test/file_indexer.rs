use super::{
    checked_rows, FileIndexConfig, FileIndexOutcome, FileIndexRequest, FileIndexer,
};
use crate::a::chunk_meta::ChunkMeta;
use crate::a::embedding_mode::EmbeddingMode::{Passage, Query};
use crate::c::passage_chunking::passage_chunker;
use crate::c::task_result::TaskResult;
use crate::d::index::Index;
use crate::g::open_entry_store::open_entry_store;
use crate::r::impl_resident_index_file::tests::Scratch;
use super::FileIndexOutcome::Indexed;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use crate::{ChunkingConfig, DeviceSelection, Precision, ResidentError, TaskOptions};
use std::fs::{read_dir, write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use crate::r::impl_resident_index_file::file_index::FileIndex;
use std::fs::read;
use crate::a::device_selection::DeviceSelection::GpuOnly;
#[test]
fn incomplete_embedding_results_are_rejected() {
    assert!(checked_rows(TaskResult::Embeddings(vec![vec![1.0; 2]]), 2, 2).is_err());
    assert!(
        checked_rows(TaskResult::Embeddings(vec![vec![1.0; 2], vec![1.0]]), 2, 2)
        .is_err()
    );
    assert!(checked_rows(TaskResult::EntryRefs(Vec::new()), 2, 2).is_err());
}
fn extra_normalize(text: &str) -> String {
    match text {
        "bad\nline" => "bad line".to_owned(),
        "Erase" => String::new(),
        _ => text.replace('é', "e").replace("Camel", " alpha beta gamma delta epsilon"),
    }
}
#[test]
fn cpu_file_index_uses_preprocessed_passages_and_original_lines() {
    let dir = Scratch::new();
    let options = TaskOptions {
        precision: Precision::MOST_PRECISE,
    };
    let config = FileIndexConfig {
        model_dir: Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("model/multilingual-e5-small"),
        devices: CpuOnly,
        chunking: ChunkingConfig {
            max_tokens: 18,
            overlap_tokens: 0,
        },
        max_file_bytes: 32 * 1024,
        workers: Some(2),
    };
    let normalized_inputs = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&normalized_inputs);
    let indexer = FileIndexer::open_with_text_normalizer(
            config,
            "test-expansion.v1",
            move |text| {
                recorded.lock().unwrap().push(text.to_owned());
                extra_normalize(text)
            },
        )
        .unwrap();
    let text = format!("CaféCamel\r\n\r\nShortCamel\r\n{}", "LastCamel ".repeat(10));
    write(dir.0.join("selected.txt"), &text).unwrap();
    write(dir.0.join("neighbor.txt"), "not selected").unwrap();
    let index = |name| {
        indexer
            .index_file(
                FileIndexRequest {
                    document_root: &dir.0,
                    relative_path: Path::new(name),
                },
                options,
            )
    };
    let Indexed(result) = index("selected.txt").unwrap() else {
        panic!("expected a file index");
    };
    assert!(result.chunk_count() > 2);
    assert_eq!(read_dir(& dir.0).unwrap().count(), 2);
    assert_eq!(* normalized_inputs.lock().unwrap(), [text.clone()]);
    let normalized = extra_normalize(&text);
    let chunker = passage_chunker(
            &indexer.tokenizer,
            indexer.chunking,
            &indexer.descriptor,
        )
        .unwrap();
    let chunks = chunker.split(&normalized).unwrap();
    let passages: Vec<_> = chunks
        .iter()
        .map(|chunk| normalized[chunk.byte_range.clone()].to_owned())
        .collect();
    for passage in &passages {
        let input = format!("passage: {passage}");
        assert!(indexer.tokenizer.encode(input, true).unwrap().len() <= 18);
    }
    let original = [
        0,
        "CaféCamel\r\n".len(),
        "CaféCamel\r\n\r\n".len(),
        "CaféCamel\r\n\r\nShortCamel\r\n".len(),
        text.len(),
    ];
    let path = dir.0.join("explicit.parquet");
    result.write_parquet(&path).unwrap();
    let reopened = open_entry_store(&path, &indexer.header, true).unwrap();
    assert_eq!(reopened.stamps().len(), passages.len());
    let mut final_line_hits = 0;
    for (i, ((id, stamp), chunk)) in reopened
        .stamps()
        .into_iter()
        .zip(&chunks)
        .enumerate()
    {
        assert_eq!((id.0, stamp.0), (i as u64 + 1, i as u64 + 1));
        let payload = reopened.read(id);
        let meta = ChunkMeta::decode(&payload.meta.0).unwrap();
        assert_eq!(meta.path, "selected.txt");
        assert_eq!(meta.line_start as usize..meta.line_end as usize, chunk.line_range);
        assert_eq!(meta.byte_start, original[meta.line_start as usize - 1] as u64);
        assert_eq!(meta.byte_end, original[meta.line_end as usize - 1] as u64);
        final_line_hits += usize::from(meta.line_start == 4 && meta.line_end == 5);
    }
    assert!(final_line_hits > 1);
    assert_eq!(indexer.header.passage_prefix, "passage: ");
    assert_eq!(indexer.header.query_prefix, "query: ");
    let query = "CaféCamel";
    let actual = indexer.embed_query(query, options).unwrap().unwrap();
    let prepared = vec![extra_normalize(query)];
    let embedded_query = indexer
        .core
        .embed(prepared.clone(), Query, None, options.precision)
        .unwrap();
    let embedded_passage = indexer
        .core
        .embed(prepared, Passage, None, options.precision)
        .unwrap();
    assert_eq!(TaskResult::Embeddings(vec![actual]), embedded_query);
    assert_ne!(embedded_query, embedded_passage);
    assert_eq!(* normalized_inputs.lock().unwrap(), [text, query.to_owned()]);
    let files = vec![
        indexer.open_file_index(& path).unwrap(), indexer.open_file_index(& path)
        .unwrap()
    ];
    let view = FileIndex::compose("selected", files).unwrap();
    let before_search = read(&path).unwrap();
    let calls = normalized_inputs.lock().unwrap().len();
    let hits = indexer.search(&view, query, result.chunk_count() * 2, options).unwrap();
    assert_eq!(hits.len(), result.chunk_count() * 2);
    assert!(hits.iter().any(| hit | hit.source == 0));
    assert!(hits.iter().any(| hit | hit.source == 1));
    assert!(
        hits.iter().all(| hit | hit.line_range.start >= 1 && hit.line_range.end <= 5)
    );
    assert_eq!(normalized_inputs.lock().unwrap().len(), calls + 1);
    assert_eq!(read(& path).unwrap(), before_search);
    let empty = FileIndex::compose("empty", Vec::new()).unwrap();
    assert!(indexer.search(& empty, query, 10, options).unwrap().is_empty());
    assert_eq!(normalized_inputs.lock().unwrap().len(), calls + 1);
    for (name, bytes) in [
        ("empty.txt", &b""[..]),
        ("binary.txt", &b"valid\0suffix"[..]),
        ("invalid.txt", &b"\xff"[..]),
        ("erased.txt", &b"Erase"[..]),
    ] {
        write(dir.0.join(name), bytes).unwrap();
        assert!(matches!(index(name).unwrap(), FileIndexOutcome::NoText));
    }
    write(dir.0.join("bad.txt"), "bad\nline").unwrap();
    assert!(matches!(index("bad.txt"), Err(ResidentError::Task(_))));
    assert!(matches!(index("absent.txt"), Err(ResidentError::Io { .. })));
    assert!(matches!(index("../neighbor.txt"), Err(ResidentError::Config(_))));
    assert_eq!(
        read_dir(& dir.0).unwrap().filter_map(Result::ok).filter(| entry | entry.path()
        .extension().is_some_and(| ext | ext == "parquet")).count(), 1
    );
    indexer.shutdown().unwrap();
}
#[test]
fn gpu_file_query_normalizes_once_and_searches_one_composed_index() {
    let dir = Scratch::new();
    let config = FileIndexConfig {
        model_dir: Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("model/multilingual-e5-small"),
        devices: GpuOnly,
        chunking: ChunkingConfig {
            max_tokens: 64,
            overlap_tokens: 0,
        },
        max_file_bytes: 4096,
        workers: Some(2),
    };
    let inputs = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&inputs);
    let indexer = FileIndexer::open_with_text_normalizer(
            config,
            "gpu-test.v1",
            move |text| {
                recorded.lock().unwrap().push(text.to_owned());
                extra_normalize(text)
            },
        )
        .unwrap();
    let texts = [
        "Café by the river.\nA boat crosses the water.\n",
        "Ein ruhiger Garten.\nBlumen wachsen im Sommer.\n",
    ];
    let options = TaskOptions {
        precision: Precision::MOST_PRECISE,
    };
    let mut files = Vec::new();
    for (ordinal, text) in texts.iter().enumerate() {
        let source = format!("source-{ordinal}.txt");
        let path = dir.0.join(format!("file-{ordinal}.parquet"));
        write(dir.0.join(&source), text).unwrap();
        let Indexed(result) = indexer
            .index_file(
                FileIndexRequest {
                    document_root: &dir.0,
                    relative_path: Path::new(&source),
                },
                options,
            )
            .unwrap() else {
            panic!("expected a searchable file");
        };
        result.write_parquet(&path).unwrap();
        files.push(indexer.open_file_index(&path).unwrap());
    }
    assert_eq!(inputs.lock().unwrap().len(), 2);
    let index = FileIndex::compose("gpu-request", files).unwrap();
    let hits = indexer.search(&index, "Café by the water", 10, options).unwrap();
    assert_eq!(inputs.lock().unwrap().len(), 3);
    assert!(hits.iter().any(| hit | hit.source == 0));
    assert!(hits.iter().any(| hit | hit.source == 1));
    assert!(
        hits.iter().all(| hit | hit.score.is_finite() && hit.line_range.start >= 1 && hit
        .line_range.end <= 4)
    );
    indexer.shutdown().unwrap();
}
