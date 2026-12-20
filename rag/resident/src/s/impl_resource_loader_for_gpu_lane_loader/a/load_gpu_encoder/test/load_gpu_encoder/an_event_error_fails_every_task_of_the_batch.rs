use crate::f::batch_runner::BatchRunner;
use crate::e::cuda_backend::CudaBackend;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_kind::DeviceKind;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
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
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_e5_subengine::gpu_e5_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_runner::gpu_runner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::token_steps::token_steps;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::convert::Into;
use std::option::Option::Some;
use std::result::Result::Err;
#[test]
fn an_event_error_fails_every_task_of_the_batch() {
    let (_manager, sub) = gpu_e5_subengine(true);
    let runner = gpu_runner(&sub);
    let (steps, tasks, pad) = token_steps(
        &[&["passage: eins"], &["passage: zwei", "passage: drei"]],
    );
    let mut batch = exec_batch(steps, Some(pad));
    let (_backend, mut lane) = gpu_laneGpuLane();
    assert_eq!(runner.run(& mut lane, & mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    let failure = EventError {
        device: Gpu(0),
        cause: "device lost".into(),
    };
    runner.collect(&mut lane, batch, Err(failure));
    for task in &tasks {
        assert_eq!(
            task_output(task), Err(ResidentTaskError::Op { kind :
            OperationKind::Embedding, device : DeviceKind::Gpu, reason : "device lost"
            .into(), })
        );
    }
    assert!(runner.closer.counters.snapshot().ops.is_empty());
}
#[test]
fn a_missing_embedding_result_does_not_leave_the_operation_open() {
    let (_manager, sub) = gpu_e5_subengine(true);
    let runner = gpu_runner(&sub);
    let (steps, tasks, pad) = token_steps(&[&["passage: one"], &["passage: two"]]);
    let mut batch = exec_batch(steps, Some(pad));
    let (_backend, mut lane) = gpu_laneGpuLane();
    assert_eq!(runner.run(& mut lane, & mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    batch.tasks[0].embedding = None;
    runner.collect(&mut lane, batch, Ok(()));
    assert_eq!(
        task_output(& tasks[0]), Err(ResidentTaskError::Op { kind :
        OperationKind::Embedding, device : DeviceKind::Gpu, reason :
        "embedding operation has no GPU result".into(), })
    );
    assert!(task_output(& tasks[1]).is_ok());
}
