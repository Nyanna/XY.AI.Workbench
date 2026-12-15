use crate::a::chunk_meta::ChunkMeta;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::a::embedding_mode::EmbeddingMode;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::model_id::ModelId;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::precision::Precision;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::scoring::Scoring;
use crate::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::cpu_engine::cpu_engine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::wait_output::wait_output;
use std::cmp::PartialEq;
use std::convert::Into;
use std::default::Default;
use std::fs;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::a::scoring::Scoring::Cosine;
use crate::c::resident_task::ResidentTask::Embed;
use crate::c::resident_task::ResidentTask::Search;
use crate::d::ram_data::RamData::Floats;
use crate::d::ram_data::RamData::HitList;
use crate::f::step_output::StepOutput::Ram;
use std::fs::remove_dir_all;

#[test]
fn search_ranks_the_matching_entry_first() {
    let (engine, store, counters, dir) = cpu_engine("cpu-handle-search");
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
    assert!(wait_output(ingest).is_ok());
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
    let search = Search {
        query: vector,
        index: IndexId("docs".into()),
        model: e5_model(),
        top_k: 2,
        scoring: Cosine,
        precision: Precision::default(),
    };
    let found = wait_output(engine.enqueue(search, TaskParams::default()).unwrap());
    let Ok(Ram(HitList(hits))) = &found else {
        panic!("search must succeed: {found:?}");
    };
    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].0, entries[1].0, "{hits:?}");
    assert!(hits[0].1 > hits[1].1, "{hits:?}");
    let ops = counters.snapshot().ops;
    assert!(ops.iter().all(| (device, _, _) | * device == DeviceClass::Cpu), "{ops:?}");
    assert!(ops.contains(& (DeviceClass::Cpu, OpClass::Embedding, 2)), "{ops:?}");
    assert!(ops.contains(& (DeviceClass::Cpu, OpClass::Similarity, 1)), "{ops:?}");
    assert!(ops.contains(& (DeviceClass::Cpu, OpClass::TopK, 1)), "{ops:?}");
    assert!(engine.shutdown().is_ok());
    drop(engine);
    drop(store);
    let _ = remove_dir_all(&dir);
}
