use crate::a::chunk_meta::ChunkMeta;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::a::embedding_mode::EmbeddingMode;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::meta_error::MetaError;
use crate::a::model_id::ModelId;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::payload_index::PayloadIndex;
use crate::a::precision::Precision;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::c::scored_hit_result::ScoredHitResult;
use crate::a::scoring::Scoring;
use crate::a::shared_bytes::SharedBytes;
use crate::a::shutdown_report::ShutdownReport;
use crate::a::stamp::Stamp;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_engine::gpu_engine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::wait_output::wait_output;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::default::Default;
use std::fs;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Fn;
use std::ops::Mul;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use crate::a::device_class::DeviceClass::Gpu;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::a::scoring::Scoring::Cosine;
use crate::c::resident_task::ResidentTask::Embed;
use crate::c::resident_task::ResidentTask::Search;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::HitList;
use crate::f::step_output::StepOutput::Ram;
use crate::r::impl_resident_stats::a::op_class::OpClass::Embedding;
use crate::r::impl_resident_stats::a::op_class::OpClass::IndexWrite;
use crate::r::impl_resident_stats::a::op_class::OpClass::L2Normalization;
use crate::r::impl_resident_stats::a::op_class::OpClass::Pooling;
use crate::r::impl_resident_stats::a::op_class::OpClass::Similarity;
use crate::r::impl_resident_stats::a::op_class::OpClass::TopK;
use std::fs::remove_dir_all;

#[test]
fn embed_and_search_run_on_the_gpu() {
    let (engine, store, counters, dir) = gpu_engine("gpu-handle-search");
    let entries = [chunk_meta_for(0), chunk_meta_for(1), chunk_meta_for(2)];
    let request = IndexWriteRequest {
        index: IndexId("docs".into()),
        entries: entries.iter().map(|(id, meta)| (*id, meta.encode())).collect(),
    };
    let passages = [
        "Bananas are yellow fruits that grow in tropical regions.",
        "Rust is a systems programming language focused on memory safety.",
        "Paris is the capital and largest city of France.",
    ];
    let ingest = engine
        .enqueue(embed_task(&passages, Some(request)), TaskParams::default())
        .unwrap();
    let written = wait_output(ingest);
    assert!(written.is_ok(), "ingest must succeed: {written:?}");
    for (id, meta) in &entries {
        assert!(
            store.index().stamp(* id).is_some(), "entry {} is not in the store", id.0
        );
        let payload = store.index().read(*id);
        assert_eq!(ChunkMeta::decode(& payload.meta).as_ref(), Ok(meta));
    }
    let query = Embed {
        texts: vec!["which programming language is built for memory safety?".into()],
        mode: Query,
        model: e5_model(),
        target: None,
    };
    let embedded = wait_output(engine.enqueue(query, TaskParams::default()).unwrap());
    let Ok(Ram(Floats(vector))) = embedded else {
        panic!("query embedding must succeed: {embedded:?}");
    };
    let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() < 1e-2, "query norm {norm}");
    let search = Search {
        query: vector,
        index: IndexId("docs".into()),
        model: e5_model(),
        top_k: 2,
        scoring: Cosine,
        precision: Precision::default(),
    };
    let found = wait_output(engine.enqueue(search, TaskParams::default()).unwrap());
    let hits = match &found {
        Ok(Ram(HitList(hits))) => hits.clone(),
        Ok(Ram(RamData::ScoredHitResult(result))) => {
            result.hits.iter().map(|hit| (hit.id, hit.score)).collect()
        }
        other => panic!("search must succeed: {other:?}"),
    };
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].0, entries[1].0, "{hits:?}");
    assert!(hits[0].1 > hits[1].1, "{hits:?}");
    let ops = counters.snapshot().ops;
    let count = |device: DeviceClass, class: OpClass| {
        ops.iter()
            .filter(|(d, c, _)| *d == device && *c == class)
            .map(|(_, _, n)| *n)
            .sum::<u64>()
    };
    let gpu = Gpu(0);
    assert_eq!(count(gpu, OpClass::Embedding), 2, "{ops:?}");
    assert_eq!(count(gpu, OpClass::Similarity), 1, "{ops:?}");
    assert_eq!(count(gpu, OpClass::TopK), 1, "{ops:?}");
    assert!(count(gpu, OpClass::IndexWrite) > 0, "{ops:?}");
    assert!(count(DeviceClass::Cpu, OpClass::Tokenization) > 0, "{ops:?}");
    let off_cpu = [
        Embedding,
        Pooling,
        L2Normalization,
        Similarity,
        TopK,
        IndexWrite,
    ];
    for class in off_cpu {
        assert_eq!(
            count(DeviceClass::Cpu, class), 0, "{class:?} ran on the CPU: {ops:?}"
        );
    }
    assert!(engine.shutdown().is_ok());
    drop(engine);
    drop(store);
    let _ = remove_dir_all(&dir);
}
