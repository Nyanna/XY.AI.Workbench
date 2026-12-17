use crate::a::chunk_chunk::ChunkChunk;
use crate::a::chunk_meta::ChunkMeta;
use crate::b::chunker::Chunker;
use crate::a::chunking_config::ChunkingConfig;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::r::impl_resident_index_tree::a::index_report::IndexReport;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::meta_error::MetaError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::payload_index::PayloadIndex;
use crate::a::precision::Precision;
use crate::q::resident::Resident;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::b::task_options::TaskOptions;
use crate::s::impl_resident_open::impl_resident_open::tests::temp_ingest::TempIngest;
use crate::b::decode_vector::decode_vector;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use crate::e::resident_descriptor::resident_descriptor;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::c::task_result::TaskResult::Embeddings;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::fs::create_dir;
use std::fs::write;
use std::iter::Iterator;
use std::ops::Fn;
use std::ops::Sub;
use std::option::Option::None;
use std::vec::Vec;
use tokenizers::Tokenizer;

#[test]
fn distinct_chunks_from_one_file_keep_their_vector_and_metadata() {
    let tmp = TempIngest::new();
    let root = tmp.0.join("sources");
    create_dir(&root).unwrap();
    let lines = ["blue green red.\n", "cat dog mouse.\n"];
    let text = lines.concat();
    write(root.join("a.txt"), &text).unwrap();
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
    let report = resident.index_tree("docs", &root, TaskOptions::default()).unwrap();
    assert_eq!((report.chunks, report.entries_written), (2, 2));
    assert_eq!(
        resident.stats().ops.iter().find(| (_, op, _) | * op == OpClass::Embedding)
        .unwrap().2, 2
    );
    let refs: Vec<_> = chunks
        .iter()
        .map(|chunk| {
            let text = &text[chunk.byte_range.clone()];
            let Embeddings(mut rows) = resident
                .core
                .embed(
                    vec![text.to_owned()],
                    Passage,
                    None,
                    TaskOptions::default().precision,
                )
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
