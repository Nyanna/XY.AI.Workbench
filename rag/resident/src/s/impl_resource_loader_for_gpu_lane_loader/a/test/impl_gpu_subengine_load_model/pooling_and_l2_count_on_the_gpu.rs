use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::e::cuda_backend::CudaBackend;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::b::index_write_request::IndexWriteRequest;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_e5_subengine::gpu_e5_subengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::gpu_runner::gpu_runner;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::single_step::single_step;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use std::ops::Fn;
use std::option::Option::None;
use std::result::Result::Ok;

#[test]
fn pooling_and_l2_count_on_the_gpu() {
    let (_manager, sub) = gpu_e5_subengine(false);
    let mut runner = gpu_runner(&sub);
    runner.dimension = 2;
    let data = embed_task(&["a"], None);
    let rows = || ChainInput::Data(StepOutput::Ram(RamData::Floats(vec![3.0, 4.0, 0.0, 2.0])));
    let (pooling, pooled) = single_step(&data, TaskId(1), OperationKind::Pooling, rows());
    let (l2, normalized) = single_step(&data, TaskId(2), OperationKind::L2Normalization, rows());
    let (_backend, mut lane) = gpu_laneGpuLane();
    assert_eq!(runner.run(&mut lane, &mut exec_batch(vec![pooling], None)), Launch::Finished);
    assert_eq!(runner.run(&mut lane, &mut exec_batch(vec![l2], None)), Launch::Finished);
    assert_eq!(task_output(&pooled), Ok(RamData::Floats(vec![3.0, 4.0, 0.0, 2.0])));
    assert_eq!(task_output(&normalized), Ok(RamData::Floats(vec![0.6, 0.8, 0.0, 1.0])));
    let ops = runner.closer.counters.snapshot().ops;
    assert!(ops.contains(&(DeviceClass::Gpu(0), OpClass::Pooling, 1)), "{ops:?}");
    assert!(ops.contains(&(DeviceClass::Gpu(0), OpClass::L2Normalization, 1)), "{ops:?}");
}
