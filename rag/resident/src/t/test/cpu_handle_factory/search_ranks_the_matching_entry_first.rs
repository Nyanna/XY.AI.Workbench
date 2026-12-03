use crate::a::embedding_mode::EmbeddingMode;
use crate::a::index_id::IndexId;
use crate::a::scoring::Scoring;
use crate::a::task_params::TaskParams;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::device_class::DeviceClass;
use crate::t::cpu_handle_factory::tests::cpu_engine::cpu_engine;
use crate::t::cpu_handle_factory::tests::wait_output::wait_output;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_task::ResidentTask;
use std::fs;
use crate::a::precision::Precision;
use std::default::Default;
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
    let query = ResidentTask::Embed {
        texts: vec!["which programming language is built for memory safety?".into()],
        mode: EmbeddingMode::Query,
        model: e5_model(),
        target: None,
    };
    let embedded = wait_output(engine.enqueue(query, TaskParams::default()).unwrap());
    let Ok(StepOutput::Ram(RamData::Floats(vector))) = embedded else {
        panic!("query embedding must succeed: {embedded:?}");
    };
    let search = ResidentTask::Search {
        query: vector,
        index: IndexId("docs".into()),
        model: e5_model(),
        top_k: 2,
        scoring: Scoring::Cosine,
        precision: Precision::default(),
    };
    let found = wait_output(engine.enqueue(search, TaskParams::default()).unwrap());
    let Ok(StepOutput::Ram(RamData::HitList(hits))) = &found else {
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
    let _ = fs::remove_dir_all(&dir);
}
