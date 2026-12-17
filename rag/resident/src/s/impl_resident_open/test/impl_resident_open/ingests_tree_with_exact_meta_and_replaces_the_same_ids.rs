use crate::a::chunk_meta::ChunkMeta;
use crate::a::chunking_config::ChunkingConfig;
use crate::a::device_class::DeviceClass;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::r::impl_resident_index_tree::a::index_report::IndexReport;
use crate::g::index_store::IndexStore;
use crate::a::meta_error::MetaError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::payload_index::PayloadIndex;
use crate::q::resident::Resident;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::a::resident_error::ResidentError;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::a::tokenizer_file_name::TOKENIZER_FILE_NAME;
use crate::b::task_options::TaskOptions;
use crate::s::impl_resident_open::impl_resident_open::tests::temp_ingest::TempIngest;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::r::impl_resident_index_tree::b::impl_resident_index_tree_with_progress::c::impl_ingest_batches_push::a::entry_id_for::entry_id_for;
use crate::e::resident_descriptor::resident_descriptor;
use std::borrow::ToOwned;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::fs::create_dir_all;
use std::fs::metadata;
use std::fs::write;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::drop;
use std::option::Option::Some;
use std::time::UNIX_EPOCH;
use tokenizers::Tokenizer;

#[test]
fn ingests_tree_with_exact_meta_and_replaces_the_same_ids() {
    let tmp = TempIngest::new();
    let root = tmp.0.join("sources");
    create_dir_all(root.join("nested")).unwrap();
    let line = "grün rot blau.\n";
    let documents = [("a.txt", "grün\n"), ("nested/b.txt", "blau\n")];
    for (name, text) in documents {
        write(root.join(name), text).unwrap();
    }
    let lines = 3;
    write(root.join("many.txt"), line.repeat(lines)).unwrap();
    write(root.join("blank.txt"), "\n  \t").unwrap();
    write(root.join("invalid.txt"), [0xff]).unwrap();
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
        let report = resident.index_tree("docs", &root, TaskOptions::default()).unwrap();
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
        let stat = metadata(root.join(name)).unwrap();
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
