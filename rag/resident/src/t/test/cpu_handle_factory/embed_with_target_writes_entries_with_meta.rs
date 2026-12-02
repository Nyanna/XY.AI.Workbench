use crate::a::index_id::IndexId;
use crate::a::task_params::TaskParams;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::chunk_meta::ChunkMeta;
use crate::t::decode_vector::decode_vector;
use crate::t::device_class::DeviceClass;
use crate::t::cpu_handle_factory::tests::cpu_engine::cpu_engine;
use crate::t::cpu_handle_factory::tests::wait_output::wait_output;
use crate::t::index_write_request::IndexWriteRequest;
use crate::t::op_class::OpClass;
use crate::t::resident_fixtures::chunk_meta_for::chunk_meta_for;
use crate::t::resident_fixtures::embed_task::embed_task;
use std::fs;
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
    let Ok(StepOutput::Ram(RamData::HitList(hits))) = &output else {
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
    let _ = fs::remove_dir_all(&dir);
}
