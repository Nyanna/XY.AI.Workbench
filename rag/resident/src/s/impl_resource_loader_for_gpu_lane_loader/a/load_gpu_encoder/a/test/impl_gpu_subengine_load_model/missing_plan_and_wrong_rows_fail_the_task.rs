use crate::f::batch_runner::BatchRunner;
use crate::a::chunk_meta::ChunkMeta;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::exec_batch::ExecBatch;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::o::index_write_runner::IndexWriteRunner;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::stamp::Stamp;
use crate::n::step_closer::StepCloser;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::chunk_meta_for::chunk_meta_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::test_lane::test_lane;
use crate::g::chain_input::ChainInput::Data;
use crate::a::operation_kind::OperationKind::IndexWrite;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;
use std::clone::Clone;
use std::convert::Into;
use std::fs::remove_dir_all;
use std::mem::drop;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn missing_plan_and_wrong_rows_fail_the_task() {
    let dir = scratch_dirScratchDir("index-write-runner-errors");
    let descriptor = e5_descriptor();
    let store = Arc::new(IndexStore::open(&dir, "docs", &descriptor).unwrap());
    let (first_id, first_meta) = chunk_meta_for(0);
    let (second_id, second_meta) = chunk_meta_for(1);
    let request = IndexWriteRequest {
        index: IndexId("docs".into()),
        entries: vec![(first_id, first_meta.encode()), (second_id, second_meta.encode())],
    };
    let data = embed_task(&["a", "b"], Some(request.clone()));
    let one_row = || Data(Ram(Floats(vec![0.5; 384])));
    let (unplanned, unplanned_task) = single_step(&data, TaskId(1), IndexWrite, one_row());
    let (short, short_task) = single_step(&data, TaskId(2), IndexWrite, one_row());
    let plans = WritePlanRegistry::new();
    plans.insert(TaskId(2), &short_task, request);
    let runner = IndexWriteRunner {
        store: Arc::clone(&store),
        plans,
        closer: test_closer(),
        dimension: descriptor.dimension,
    };
    runner.run(&mut test_lane(), &mut exec_batch(vec![unplanned, short], None));

    assert!(matches!(
        task_output(&unplanned_task),
        Err(ResidentTaskError::Op { kind: IndexWrite, device: DeviceKind::Cpu, .. })
    ));
    assert!(matches!(task_output(&short_task), Err(ResidentTaskError::Contract(_))));
    assert!(store.index().stamps().is_empty());
    assert!(runner.closer.counters.snapshot().ops.is_empty());
    drop(store);
    let _ = remove_dir_all(&dir);
}
