use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::a::entry_id::EntryId;
use crate::b::exec_batch::ExecBatch;
use crate::g::index_store::IndexStore;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::c::model_descriptor::ModelDescriptor;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::a::resident_error::ResidentError;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::o::score_runner::ScoreRunner;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::search_task::search_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::test_closer::test_closer;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::test_lane::test_lane;
use std::clone::Clone;
use std::fs;
use std::mem::drop;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Arc;
use crate::a::operation_kind::OperationKind::TopK;
use crate::d::ram_data::RamData::HitList;
use crate::f::step_output::StepOutput::Ram;
use crate::g::chain_input::ChainInput::Data;
use std::fs::remove_dir_all;

#[test]
fn top_k_keeps_the_best_hits_in_rank_order() {
    let dir = scratch_dirScratchDir("score-runner-top-k");
    let store = Arc::new(IndexStore::open(&dir, "docs", &e5_descriptor()).unwrap());
    let hits = vec![
        (EntryId(3), 0.1),
        (EntryId(4), f32::NAN),
        (EntryId(2), 0.9),
        (EntryId(1), 0.9),
        (EntryId(5), 0.5),
    ];
    let input = Data(Ram(HitList(hits)));
    let (top, top_task) = single_step(&search_task(3), TaskId(1), TopK, input);
    let runner = ScoreRunner { store: Arc::clone(&store), closer: test_closer() };
    runner.run(&mut test_lane(), &mut exec_batch(vec![top], None));
    assert_eq!(
        task_output(&top_task),
        Ok(RamData::HitList(vec![(EntryId(1), 0.9), (EntryId(2), 0.9), (EntryId(5), 0.5)]))
    );
    assert_eq!(runner.closer.counters.snapshot().ops, vec![(DeviceClass::Cpu, OpClass::TopK, 1)]);
    drop(store);
    let _ = remove_dir_all(&dir);
}
