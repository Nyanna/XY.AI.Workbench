use super::FileIndex;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD::F16;
use crate::a::entry_id::EntryId;
use crate::a::payload_ref::PayloadRef;
use crate::a::precision::Precision;
use crate::a::scoring::Scoring::Cosine;
use crate::a::shared_bytes::SharedBytes;
use crate::a::snapshot_token::SnapshotToken;
use crate::a::source_ref::SourceRef;
use crate::a::stamp::Stamp;
use crate::a::tokenizer_fingerprint::TokenizerFingerprint;
use crate::b::entry_data::EntryData;
use crate::b::index_header::IndexHeader;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::d::index::Index;
use crate::d::scope::Scope::All;
use crate::d::snapshot::Snapshot;
use crate::e::similarity_params::SimilarityParams;
use crate::o::similarity_step_with::b::run_similarity::run_similarity::run_similarity;
use crate::r::impl_resident_index_file::tests::SnapshotArtifact;
use crate::r::impl_resident_index_file::tests::Scratch;
use half::f16;
use std::fs::{read, rename, write};
use std::path::Path;
use crate::a::device_selection::DeviceSelection;
use crate::a::device_selection::DeviceSelection::{CpuOnly, GpuOnly};
use crate::p::resident_core::resident_core::ResidentCore;
use std::sync::Arc;
use std::iter::once;
use std::fs::{create_dir, remove_dir, remove_file};
use crate::a::cpu_subengine_name::CPU_SUBENGINE_NAME;
use crate::a::gpu_subengine_name::gpu_subengine_name;
use crate::a::model_id::ModelId;
use crate::a::resident_resolver::ResidentResolver;
use crate::b::device_counters::DeviceCounters;
use crate::e::model_registry::ModelRegistry;
use crate::h::queue_registrations::QueueRegistrations;
use crate::i::cpu_deps::CpuDeps;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::l::late_sink::LateSink;
use crate::m::resident_values::ResidentValues;
use crate::r::cpu_handle_factory::cpu_handle_factory;
use crate::s::gpu_handle_factory::gpu_handle_factory;
use crate::s::impl_resident_open::a::impl_resident_core_open::impl_resident_core_open::{
    resident_cpu_setup, resident_gpu_setup,
};
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_engine_builder::ResidentEngineBuilder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_plan_error::resident_plan_error;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_batch_probe::resident_batch_probe;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_gpu_config::resident_gpu_config;
use crate::g::index_store::IndexStore;
use std::time::{Duration, Instant};
fn header(root: &Path) -> IndexHeader {
    let mut descriptor = ModelDescriptor::e5_small_default(root, F16);
    descriptor.dimension = 2;
    IndexHeader::from_descriptor(
            &descriptor,
            "fixture",
            TokenizerFingerprint("fnv1a64:000000000000002a".into()),
            "resident.file.v1:fixture",
        )
        .unwrap()
}
fn vector(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|&value| f16::from_f32(value).to_le_bytes()).collect()
}
fn artifact(root: &Path, name: &str, values: &[[f32; 2]]) -> SnapshotArtifact {
    let entries = values
        .iter()
        .enumerate()
        .map(|(ordinal, values)| {
            let local = ordinal as u64 + 1;
            let meta = ChunkMeta {
                root: root.display().to_string(),
                path: name.to_owned(),
                byte_start: 0,
                byte_end: 5,
                line_start: local as u32,
                line_end: local as u32 + 1,
                chunk: ordinal as u32,
                file_len: 5,
                mtime_secs: 0,
                mtime_nanos: Some(0),
            };
            SnapshotEntry {
                id: EntryId(local),
                stamp: Stamp(local),
                data: EntryData::new(
                    SharedBytes(vector(values).into()),
                    SourceRef::from_meta(&meta.encode()).unwrap(),
                ),
            }
        })
        .collect();
    SnapshotArtifact {
        header: header(root),
        snapshot: Snapshot {
            token: SnapshotToken(0),
            max_stamp: values.len() as u64,
            entries,
        },
    }
}
fn open(root: &Path, name: &str, values: &[[f32; 2]]) -> FileIndex {
    let result = artifact(root, name, values);
    let path = root.join(name);
    result.write_parquet(&path).unwrap();
    FileIndex::open(&path, &result.header).unwrap()
}
#[test]
fn global_top_k_can_take_every_winner_from_one_child_without_a_model() {
    let dir = Scratch::new();
    let first = open(&dir.0, "a.parquet", &[[1.0, 0.0], [0.9, 0.1], [0.0, 1.0]]);
    let second = open(&dir.0, "b.parquet", &[[-1.0, 0.0]]);
    let before = read(dir.0.join("a.parquet")).unwrap();
    let view = FileIndex::compose("selected", vec![first, second]).unwrap();
    assert_eq!(view.name(), "selected");
    let index: &dyn Index = &view;
    let params = SimilarityParams {
        index: index.id(),
        top_k: 2,
        scope: All,
        scoring: Cosine,
        precision: Precision::new(255),
        extensions: Default::default(),
    };
    let output = run_similarity(&index, &[vec![1.0, 0.0]], &params).unwrap();
    let hits = &output.per_query[0];
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(| hit | (view.source) (hit.id).unwrap() == 0));
    assert_eq!(hits[0].id, EntryId(1));
    assert_eq!(hits[1].id, EntryId(2));
    assert_eq!(before, read(dir.0.join("a.parquet")).unwrap());
}
#[test]
fn delegated_mutation_and_delete_persist_only_at_existing_child_paths() {
    let dir = Scratch::new();
    let first = open(&dir.0, "a.parquet", &[[1.0, 0.0]]);
    let second = open(&dir.0, "b.parquet", &[[0.0, 1.0]]);
    let view = FileIndex::compose("selected", vec![first, second]).unwrap();
    let mut meta = ChunkMeta::decode(&view.index.read(EntryId(1)).meta).unwrap();
    meta.line_start = 8;
    meta.line_end = 10;
    let bytes = vector(&[0.5, 0.5]);
    view.index
        .write(
            EntryId(1),
            PayloadRef {
                vector: &bytes,
                meta: &meta.encode(),
            },
        )
        .unwrap();
    view.index.delete(EntryId((1u64 << 32) | 1)).unwrap().unwrap();
    view.save().unwrap();
    let reopened = FileIndex::open(&dir.0.join("a.parquet"), &header(&dir.0)).unwrap();
    let row = reopened.index.read(EntryId(1));
    assert_eq!(&* row.vector, bytes.as_slice());
    assert_eq!(ChunkMeta::decode(& row.meta).unwrap().line_start, 8);
    let deleted = FileIndex::open(&dir.0.join("b.parquet"), &header(&dir.0)).unwrap();
    assert!(deleted.index.stamps().is_empty());
    assert!(! dir.0.join("selected.parquet").exists());
    view.save().unwrap();
}
#[test]
fn lazy_persistence_checks_elapsed_time_only_after_mutation() {
    let scratch = Scratch::new();
    let path = scratch.0.join("lazy.parquet");
    let _ = open(&scratch.0, "lazy.parquet", &[[1.0, 0.0]]);
    let store = Arc::new(IndexStore::open_path(&path, &header(&scratch.0)).unwrap());
    let index = FileIndex::from_store(Arc::clone(&store));
    let old = read(&path).unwrap();
    let write = |first, second| {
        let row = index.read(EntryId(1));
        index
            .write(
                EntryId(1),
                PayloadRef {
                    vector: &vector(&[first, second]),
                    meta: &row.meta,
                },
            )
            .unwrap();
    };
    store.persistence.lock().last_save = Instant::now()
        .checked_sub(Duration::from_secs(181));
    write(0.0, 1.0);
    assert_eq!(read(& path).unwrap(), old);
    index.set_lazy_persistence(true).unwrap();
    assert_eq!(read(& path).unwrap(), old);
    write(0.5, 0.5);
    let lazy = read(&path).unwrap();
    assert_ne!(lazy, old);
    write(0.25, 0.75);
    assert_eq!(read(& path).unwrap(), lazy);
    index.save().unwrap();
    let explicit = read(&path).unwrap();
    assert_ne!(explicit, lazy);
    assert!(
        store.persistence.lock().last_save.unwrap().elapsed() < Duration::from_secs(180)
    );
    write(0.75, 0.25);
    assert_eq!(read(& path).unwrap(), explicit);
}
#[test]
fn a_failed_child_save_is_reported_other_children_are_saved_and_retry_remains_possible() {
    let dir = Scratch::new();
    let first = open(&dir.0, "first.parquet", &[[1.0, 0.0]]);
    let second = open(&dir.0, "second.parquet", &[[0.0, 1.0]]);
    let view = FileIndex::compose("selected", vec![first, second]).unwrap();
    let changed = vector(&[0.5, 0.5]);
    for id in [EntryId(1), EntryId((1u64 << 32) | 1)] {
        let meta = view.index.read(id).meta;
        view.index
            .write(
                id,
                PayloadRef {
                    vector: &changed,
                    meta: &meta,
                },
            )
            .unwrap();
    }
    let before_save = view.index.subscribe().current();
    let path = dir.0.join("first.parquet");
    remove_file(&path).unwrap();
    create_dir(&path).unwrap();
    assert!(view.save().is_err());
    assert_eq!(view.index.subscribe().current(), before_save);
    let saved = FileIndex::open(&dir.0.join("second.parquet"), &header(&dir.0)).unwrap();
    assert_eq!(&* saved.index.read(EntryId(1)).vector, changed.as_slice());
    remove_dir(&path).unwrap();
    view.save().unwrap();
    let retried = FileIndex::open(&path, &header(&dir.0)).unwrap();
    assert_eq!(&* retried.index.read(EntryId(1)).vector, changed.as_slice());
}
#[test]
fn open_handles_survive_atomic_replacement_and_new_handles_see_replacement() {
    let dir = Scratch::new();
    let original = open(&dir.0, "a.parquet", &[[1.0, 0.0]]);
    let replacement = artifact(&dir.0, "a.parquet", &[[0.0, 1.0]]);
    replacement.write_parquet(&dir.0.join("replacement.parquet")).unwrap();
    rename(dir.0.join("replacement.parquet"), dir.0.join("a.parquet")).unwrap();
    assert_eq!(
        &* original.index.read(EntryId(1)).vector, vector(& [1.0, 0.0]).as_slice()
    );
    let current = FileIndex::open(&dir.0.join("a.parquet"), &header(&dir.0)).unwrap();
    assert_eq!(
        &* current.index.read(EntryId(1)).vector, vector(& [0.0, 1.0]).as_slice()
    );
}
#[test]
fn missing_corrupt_and_incompatible_files_do_not_create_empty_indexes() {
    let dir = Scratch::new();
    let expected = header(&dir.0);
    let path = dir.0.join("missing.parquet");
    assert!(FileIndex::open(& path, & expected).is_err());
    assert!(! path.exists());
    write(&path, b"not parquet").unwrap();
    assert!(FileIndex::open(& path, & expected).is_err());
    let file = open(&dir.0, "valid.parquet", &[[1.0, 0.0]]);
    let mut wrong = expected;
    wrong.preprocessing_id = "other".into();
    assert!(FileIndex::open(& dir.0.join("valid.parquet"), & wrong).is_err());
    let mut incompatible = open(&dir.0, "other.parquet", &[[0.0, 1.0]]);
    incompatible.header = Some(wrong);
    assert!(FileIndex::compose("bad", vec![file, incompatible]).is_err());
}
#[test]
fn empty_wrapper_is_named_mutable_contract_and_persistable_without_files() {
    let view = FileIndex::compose("empty", Vec::new()).unwrap();
    assert_eq!(view.name(), "empty");
    assert!(view.index.stamps().is_empty());
    view.save().unwrap();
    assert!(FileIndex::compose("", Vec::new()).is_err());
}
fn wide_open(root: &Path, name: &str, values: &[[f32; 2]]) -> FileIndex {
    let mut result = artifact(root, name, values);
    result.header.dimension = 384;
    for entry in &mut result.snapshot.entries {
        let mut bytes = entry.data.vector.0.to_vec();
        bytes.resize(384 * 2, 0);
        entry.data = EntryData::new(
            SharedBytes(bytes.into()),
            entry.data.source.clone(),
        );
    }
    let path = root.join(name);
    result.write_parquet(&path).unwrap();
    FileIndex::open(&path, &result.header).unwrap()
}
fn assert_request_path(devices: DeviceSelection) {
    let dir = Scratch::new();
    let first = wide_open(&dir.0, "first.parquet", &[[1.0, 0.0], [0.9, 0.1]]);
    let second = wide_open(&dir.0, "second.parquet", &[[0.8, 0.2]]);
    let view = FileIndex::compose("chosen", vec![first, second]).unwrap();
    let descriptor = ModelDescriptor::e5_small_default(&dir.0, F16);
    for path in descriptor.weight_paths.iter().chain(once(&descriptor.config_path)) {
        write(path, b"calibration identity fixture").unwrap();
    }
    let core = ResidentCore::open_index(
            descriptor,
            devices,
            Some(2),
            Arc::clone(&view.index),
        )
        .unwrap();
    let mut query = vec![0.0; 384];
    query[0] = 1.0;
    let hits = core
        .similarity(query.clone(), &view.name(), 2, Precision::MOST_PRECISE)
        .unwrap();
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(| hit | (view.source) (hit.id).unwrap() == 0));
    let id = EntryId(1);
    let row = view.index.read(id);
    let mut changed = vec![0.0; 384];
    changed[1] = 1.0;
    let bytes = vector(&changed);
    view.index
        .write(
            id,
            PayloadRef {
                vector: &bytes,
                meta: &row.meta,
            },
        )
        .unwrap();
    let hits = core.similarity(query, &view.name(), 2, Precision::MOST_PRECISE).unwrap();
    assert_eq!(hits.len(), 2);
    assert!(hits.iter().all(| hit | hit.id != id));
    assert!(hits.iter().any(| hit | (view.source) (hit.id).unwrap() == 1));
    view.index.delete(EntryId((1u64 << 32) | 1)).unwrap();
    let mut query = vec![0.0; 384];
    query[0] = 1.0;
    let remaining = core
        .similarity(query, &view.name(), 10, Precision::MOST_PRECISE)
        .unwrap();
    assert_eq!(remaining.len(), 2);
    assert!(remaining.iter().all(| hit | (view.source) (hit.id).unwrap() == 0));
    drop(core);
    let baseline = FileIndex::open(
            &dir.0.join("first.parquet"),
            view.header.as_ref().unwrap(),
        )
        .unwrap();
    assert_ne!(&* baseline.index.read(id).vector, bytes.as_slice());
}
#[test]
fn cpu_request_scoring_uses_one_normal_index_without_an_embedding_model() {
    assert_request_path(CpuOnly);
}
#[test]
fn gpu_request_scoring_reconciles_prefixed_ids_and_mapped_stamps_without_a_model() {
    assert_request_path(GpuOnly);
}
#[test]
fn a_view_exceeding_gpu_residency_fails_instead_of_returning_partial_top_k() {
    let dir = Scratch::new();
    let rows = vec![[1.0, 0.0]; 6000];
    let first = wide_open(&dir.0, "first.parquet", &rows);
    let second = wide_open(&dir.0, "second.parquet", &rows);
    let view = FileIndex::compose("oversized", vec![first, second]).unwrap();
    assert!(view.index.stamps().len() * 384 * 2 > 8 * 1024 * 1024);
    let descriptor = ModelDescriptor::e5_small_default(&dir.0, F16);
    let model = ModelId(descriptor.model_id.clone());
    let counters = Arc::new(DeviceCounters::new());
    let plans = WritePlanRegistry::new();
    let late = LateSink::new();
    let cpu = resident_cpu_setup(
        &descriptor,
        false,
        Vec::new(),
        plans.clone(),
        Arc::clone(&counters),
    );
    let mut gpu = resident_gpu_setup(
        0,
        &descriptor,
        vec![Arc::clone(& view.index)],
        plans.clone(),
        Arc::clone(&counters),
    );
    gpu.gpu = resident_gpu_config(8 << 20, 8 << 20);
    gpu.segment_rows = 64;
    gpu.require_complete = true;
    let deps = CpuDeps {
        models: Arc::new(ModelRegistry::with_builtin()),
        registrations: Arc::new(QueueRegistrations::new()),
    };
    let engine = ResidentEngineBuilder::new()
        .model(descriptor)
        .task_resolver(Arc::new(ResidentResolver::new()))
        .value_builder(
            Arc::new(ResidentValues {
                late: late.clone(),
                plans: plans.clone(),
            }),
        )
        .plan_error(resident_plan_error())
        .batch_probe(resident_batch_probe())
        .index(view.index.id(), Arc::clone(&view.index))
        .handle_with(CPU_SUBENGINE_NAME, cpu_handle_factory(cpu, deps))
        .handle_with(gpu_subengine_name(0), gpu_handle_factory(gpu))
        .start()
        .unwrap();
    assert!(late.bind(engine.sink()));
    let core = ResidentCore {
        engine,
        indexes: Vec::new(),
        counters,
        plans,
        model,
        dimension: 384,
    };
    let mut query = vec![0.0; 384];
    query[0] = 1.0;
    match core.similarity(query, &view.name(), 2, Precision::MOST_PRECISE) {
        Err(error) => {
            let message = error.to_string();
            assert!(message.contains("residency"), "{message}");
        }
        Ok(_) => panic!("a partial resident view must not produce hits"),
    }
}
