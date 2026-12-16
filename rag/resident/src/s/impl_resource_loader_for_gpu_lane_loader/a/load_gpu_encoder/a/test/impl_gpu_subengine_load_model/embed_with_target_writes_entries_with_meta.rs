use crate::a::chunk_meta::ChunkMeta;
use crate::a::d_type_d::DTypeD;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::a::meta_error::MetaError;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::payload_index::PayloadIndex;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::shared_bytes::SharedBytes;
use crate::a::shutdown_report::ShutdownReport;
use crate::a::stamp::Stamp;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::cpu_engine::cpu_engine;
use crate::b::decode_vector::decode_vector;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::wait_output::wait_output;
use crate::d::ram_data::RamData::HitList;
use crate::f::step_output::StepOutput::Ram;
use std::cmp::PartialEq;
use std::convert::Into;
use std::default::Default;
use std::fs::remove_dir_all;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Mul;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn embed_with_target_writes_entries_with_meta() {
    let (engine, store, counters, dir) = cpu_engine("cpu-handle-write");
    let entries = [chunk_meta_for(0), chunk_meta_for(1)];
    let request = IndexWriteRequest {
        index: IndexId("docs".into()),
        entries: entries.iter().map(|(id, meta)| (*id, meta.encode())).collect(),
    };
    let texts = [
        "Rust is a systems programming language.",
        "Bananas are yellow fruits.",
    ];
    let task = engine
        .enqueue(embed_task(&texts, Some(request)), TaskParams::default())
        .unwrap();
    let expected: Vec<_> = entries.iter().map(|(id, _)| (*id, 0.0)).collect();
    let output = wait_output(task);
    let Ok(Ram(HitList(hits))) = &output else {
        panic!("the index write must succeed: {output:?}");
    };
    assert_eq!(hits, & expected);
    let index = store.index();
    assert_eq!(index.stamps().len(), 2);
    for (id, meta) in &entries {
        let payload = index.read(*id);
        assert_eq!(ChunkMeta::decode(& payload.meta).as_ref(), Ok(meta));
        let vector = decode_vector(index.dtype(), &payload.vector).unwrap();
        assert_eq!(vector.len(), 384);
        let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
        assert!((norm - 1.0).abs() <= 1e-3, "norm {norm}");
    }
    let ops = counters.snapshot().ops;
    assert!(ops.iter().all(| (device, _, _) | * device == DeviceClass::Cpu), "{ops:?}");
    assert!(ops.contains(& (DeviceClass::Cpu, OpClass::Embedding, 1)), "{ops:?}");
    assert!(ops.contains(& (DeviceClass::Cpu, OpClass::IndexWrite, 1)), "{ops:?}");
    assert!(engine.shutdown().is_ok());
    drop(engine);
    drop(store);
    let _ = remove_dir_all(&dir);
}
