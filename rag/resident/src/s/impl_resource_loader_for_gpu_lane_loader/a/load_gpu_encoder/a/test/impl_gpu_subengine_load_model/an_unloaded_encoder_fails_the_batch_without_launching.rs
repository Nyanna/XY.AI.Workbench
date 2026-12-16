use crate::f::batch_runner::BatchRunner;
use crate::e::cuda_backend::CudaBackend;
use crate::a::device_kind::DeviceKind;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::init_request::InitRequest;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::operation_kind::OperationKind;
use crate::e::pending_encode::PendingEncode;
use crate::d::ram_data::RamData;
use crate::c::resident_task::ResidentTask;
use crate::f::step_output::StepOutput;
use crate::f::task::Task;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_e5_subengine::gpu_e5_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_runner::gpu_runner;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_output::task_output;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::token_steps::token_steps;
use crate::b::resident_task_error::ResidentTaskError::Op;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::time::Instant;

#[test]
fn an_unloaded_encoder_fails_the_batch_without_launching() {
    let (_manager, sub) = gpu_e5_subengine(false);
    let runner = gpu_runner(&sub);
    let (steps, tasks, pad) = token_steps(&[&["passage: eins"]]);
    let mut batch = exec_batch(steps, Some(pad));
    let (_backend, mut lane) = gpu_laneGpuLane();
    assert_eq!(runner.run(&mut lane, &mut batch), Launch::Finished);
    let Err(Op { kind, device, reason }) = task_output(&tasks[0]) else {
        panic!("the batch must fail");
    };
    assert_eq!((kind, device), (OperationKind::Embedding, DeviceKind::Gpu));
    assert!(reason.contains("not loaded"), "{reason}");
    assert!(runner.pending.lock().unwrap().is_empty());
    assert!(matches!(
        sub.request_model(&e5_model(), 9, Instant::now()).unwrap(),
        InitRequest::Started(_)
    ));
}
