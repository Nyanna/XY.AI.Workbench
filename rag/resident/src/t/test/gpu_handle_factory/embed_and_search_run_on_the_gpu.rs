use crate::a::embedding_mode::EmbeddingMode;
use crate::a::index_id::IndexId;
use crate::a::precision::Precision;
use crate::a::scoring::Scoring;
use crate::a::task_params::TaskParams;
use crate::d::index::Index;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::device_class::DeviceClass;
use crate::t::gpu_handle_factory::tests::gpu_engine::gpu_engine;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_task::ResidentTask;
use std::default::Default;
use std::fs;
use crate::t::resident_fixtures::wait_output::wait_output;
use crate::t::chunk_meta::ChunkMeta;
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
    let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
    assert!((norm - 1.0).abs() < 1e-2, "query norm {norm}");
    let search = ResidentTask::Search {
        query: vector,
        index: IndexId("docs".into()),
        model: e5_model(),
        top_k: 2,
        scoring: Scoring::Cosine,
        precision: Precision::default(),
    };
    let found = wait_output(engine.enqueue(search, TaskParams::default()).unwrap());
    let hits = match &found {
        Ok(StepOutput::Ram(RamData::HitList(hits))) => hits.clone(),
        Ok(StepOutput::Ram(RamData::ScoredHitResult(result))) => {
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
    let gpu = DeviceClass::Gpu(0);
    assert_eq!(count(gpu, OpClass::Embedding), 2, "{ops:?}");
    assert_eq!(count(gpu, OpClass::Similarity), 1, "{ops:?}");
    assert_eq!(count(gpu, OpClass::TopK), 1, "{ops:?}");
    assert!(count(gpu, OpClass::IndexWrite) > 0, "{ops:?}");
    assert!(count(DeviceClass::Cpu, OpClass::Tokenization) > 0, "{ops:?}");
    let off_cpu = [
        OpClass::Embedding,
        OpClass::Pooling,
        OpClass::L2Normalization,
        OpClass::Similarity,
        OpClass::TopK,
        OpClass::IndexWrite,
    ];
    for class in off_cpu {
        assert_eq!(
            count(DeviceClass::Cpu, class), 0, "{class:?} ran on the CPU: {ops:?}"
        );
    }
    assert!(engine.shutdown().is_ok());
    drop(engine);
    drop(store);
    let _ = fs::remove_dir_all(&dir);
}
