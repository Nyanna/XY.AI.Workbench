use crate::f::allocator::Allocator;
use crate::g::allocator_set::AllocatorSet;
use crate::f::batch_runner::BatchRunner;
use crate::e::bookkeeping::Bookkeeping;
use crate::e::cuda_backend::CudaBackend;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::e::device_result::DeviceResult;
use crate::r::impl_resident_stats::b::device_stats::DeviceStats;
use crate::l::engine_step::EngineStep;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::e::lane::Lane;
use crate::c::lane_error::LaneError;
use crate::a::launch::Launch;
use crate::r::impl_resident_stats::a::op_class::OpClass;
use crate::b::region_handle::RegionHandle;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::device_token_steps::device_token_steps;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::exec_batch_fn::exec_batch;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_arena_subengine::gpu_arena_subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_lane_gpu_lane::gpu_laneGpuLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::gpu_runner::gpu_runner;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::b::gpu_workspace_for::gpu_workspace_for;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::load_gpu_encoder::tests::task_output::task_output;
use crate::a::arena_kind::ArenaKind::Workspace;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Device;
use std::clone::Clone;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
#[test]
fn embedding_outputs_stay_in_the_workspace() {
    let texts: [&[&str]; 2] = [
        &[
            "passage: Rust is a systems programming language focused on safety and speed.",
            "passage: Hallo",
        ],
        &["passage: Bananen sind gelb."],
    ];
    let (_manager, sub) = gpu_arena_subengine(true);
    let workspace = Arc::new(gpu_workspace_for(&sub).unwrap());
    let mut runner = gpu_runner(&sub);
    runner.workspace = Some(Arc::clone(&workspace));
    let (_backend, mut lane) = gpu_laneGpuLane();
    let (steps, host_tasks, pad) = device_token_steps(&texts, true);
    let mut batch = exec_batch(steps, Some(pad));
    assert_eq!(runner.run(& mut lane, & mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    runner.collect(&mut lane, batch, Ok(()));
    let (steps, device_tasks, pad) = device_token_steps(&texts, false);
    let mut batch = exec_batch(steps, Some(pad));
    assert_eq!(runner.run(& mut lane, & mut batch), Launch::Pending);
    lane.record_event().unwrap().wait().unwrap();
    runner.collect(&mut lane, batch, Ok(()));
    let allocator = workspace.allocators.allocator(Workspace).unwrap();
    for (host, device) in host_tasks.iter().zip(&device_tasks) {
        let Ok(Floats(expected)) = task_output(host) else {
            panic!("the materializing run must embed every task");
        };
        let result = match device.result() {
            Some(Ok(Device(result))) => result.clone(),
            other => panic!("the output must stay on the device: {other:?}"),
        };
        assert!(allocator.bookkeeping.is_live(& result.handle));
        assert_eq!(workspace.read_rows(& result, 384).unwrap(), expected);
        workspace.release(result.handle);
        assert!(! allocator.bookkeeping.is_live(& result.handle));
    }
    assert_eq!(
        runner.closer.counters.snapshot().ops, vec![(DeviceClass::Gpu(0),
        OpClass::Embedding, 4)]
    );
}
#[test]
fn discarding_embedding_operations_releases_their_workspace_regions() {
    let (_manager, sub) = gpu_arena_subengine(true);
    let workspace = Arc::new(gpu_workspace_for(&sub).unwrap());
    let mut runner = gpu_runner(&sub);
    runner.workspace = Some(Arc::clone(&workspace));
    let (steps, tasks, pad) = device_token_steps(
        &[&["passage: eins"], &["passage: zwei"]],
        false,
    );
    let mut batch = exec_batch(steps, Some(pad));
    let (_backend, mut lane) = gpu_laneGpuLane();
    assert_eq!(runner.run(& mut lane, & mut batch), Launch::Pending);
    let regions = [0, 1]
        .map(|i| batch.tasks[i].embedding.as_ref().unwrap().region.unwrap());
    let allocator = workspace.allocators.allocator(Workspace).unwrap();
    for region in &regions {
        assert!(allocator.bookkeeping.is_live(region));
    }
    lane.record_event().unwrap().wait().unwrap();
    runner.discard(&mut batch);
    for region in &regions {
        assert!(! allocator.bookkeeping.is_live(region));
    }
    for step in &batch.tasks {
        assert!(step.embedding.is_none());
    }
    for task in &tasks {
        assert!(task.result().is_none());
    }
}
