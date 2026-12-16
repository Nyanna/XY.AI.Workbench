use crate::a::closed_gate::ClosedGate;
use crate::b::device_counters::DeviceCounters;
use crate::o::engine::Engine;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::f::entry_gpu::EntryGpu;
use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::n::expansion::Expansion;
use crate::h::expansion_control::ExpansionControl;
use crate::g::gpu_completion::GpuCompletion;
use crate::g::index_store::IndexStore;
use crate::b::index_write_request::IndexWriteRequest;
use crate::c::mock_event_control::MockEventControl;
use crate::c::notification_topology::NotificationTopology;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::l::planner_handle::PlannerHandle;
use crate::i::processor::Processor;
use crate::d::queue::Queue;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::resource_kind::ResourceKind;
use crate::a::shutdown_report::ShutdownReport;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::f::step_output::StepOutput;
use crate::j::subengine_handle::SubengineHandle;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::build_worker_loop::build_worker_loop;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::gpu_engine::gpu_engine;
use crate::a::lock::lock;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;
use std::clone::Clone;
use std::cmp::PartialOrd;
use std::default::Default;
use std::fs::remove_dir_all;
use std::mem::drop;
use std::ops::Add;
use std::ops::Fn;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;
use std::thread::scope as thread_scope;
use std::thread::yield_now;
use std::time::Duration;
use std::time::Instant;

#[test]
fn shutdown_cancels_a_synchronized_gpu_batch() {
    let (engine, store, _, dir) = gpu_engine("gpu-shutdown-cancellation");
    engine.processor.stop_workers();
    let task = engine
        .enqueue(embed_task(&["A pending GPU embedding."], None), TaskParams::default())
        .unwrap();
    let make_worker = |gpu_worker| build_worker_loop(
        gpu_worker,
        &engine.routes,
        &engine.wiring.completion,
        Expansion {
            processor: Arc::downgrade(&engine.processor),
            topology: Arc::clone(&engine.wiring.topology),
            control: Arc::clone(&engine.wiring.control),
            gate: Arc::clone(&engine.gate),
            plan_error: Arc::clone(&engine.wiring.plan_error),
        },
    );
    let mut gpu = make_worker(true);
    let mut general = make_worker(false);
    let deadline = Instant::now() + Duration::from_secs(120);
    while lock(&engine.wiring.completion.entries).is_empty() {
        assert!(Instant::now() < deadline, "no GPU batch was launched");
        let (_, hints) = gpu.step_gpu(Instant::now());
        general.step_general(Instant::now(), &hints);
        yield_now();
    }
    let (event, control) = Event::mock();
    {
        let mut entries = lock(&engine.wiring.completion.entries);
        assert_eq!(entries.len(), 1);
        entries[0].event.wait().unwrap();
        entries[0].event = event;
    }
    drop(gpu);
    drop(general);
    assert_eq!(task.state(), TaskState::Claimed);
    thread_scope(|scope| {
        let shutdown = scope.spawn(|| engine.shutdown());
        while !lock(&engine.wiring.completion.entries).is_empty() {
            yield_now();
        }
        let state_before_sync = task.state();
        let was_blocked = !shutdown.is_finished();
        control.complete();
        shutdown.join().unwrap().unwrap();
        assert!(was_blocked);
        assert_eq!(state_before_sync, TaskState::Claimed);
    });
    assert_eq!(task.state(), TaskState::Cancelled);
    assert!(matches!(task.result(), Some(Err(TaskError::Cancelled))));
    assert!(lock(& engine.wiring.completion.entries).is_empty());
    for kind in [Cpu, Gpu, Shared] {
        assert!(engine.wiring.ops_queue(kind).is_empty());
    }
    drop(engine);
    drop(store);
    let _ = remove_dir_all(dir);
}
