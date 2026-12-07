use crate::a::lock::lock;
use crate::a::queue_kind::QueueKind;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::d::event::Event;
use crate::n::expansion::Expansion;
use crate::r::impl_engine_builder_start::impl_engine_builder_start::build_worker_loop;
use crate::t::gpu_handle_factory::tests::gpu_engine::gpu_engine;
use std::fs;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use crate::t::resident_fixtures::embed_task::embed_task;
#[test]
fn shutdown_cancels_a_synchronized_gpu_batch() {
    let (engine, store, _, dir) = gpu_engine("gpu-shutdown-cancellation");
    lock(&engine.pool).take().unwrap().stop();
    let task = engine
        .enqueue(embed_task(&["A pending GPU embedding."], None), TaskParams::default())
        .unwrap();
    let mut worker = build_worker_loop(
        &engine.routes,
        &engine.wiring.completion,
        Expansion {
            processor: Arc::clone(&engine.processor),
            topology: Arc::clone(&engine.wiring.topology),
            control: Arc::clone(&engine.wiring.control),
            gate: Arc::clone(&engine.gate),
            plan_error: Arc::clone(&engine.wiring.plan_error),
        },
    );
    let deadline = Instant::now() + Duration::from_secs(120);
    while lock(&engine.wiring.completion.entries).is_empty() {
        assert!(Instant::now() < deadline, "no GPU batch was launched");
        worker.step(Instant::now());
        thread::yield_now();
    }
    let (event, control) = Event::mock();
    {
        let mut entries = lock(&engine.wiring.completion.entries);
        assert_eq!(entries.len(), 1);
        entries[0].event.wait().unwrap();
        entries[0].event = event;
    }
    drop(worker);
    assert_eq!(task.state(), TaskState::Claimed);
    thread::scope(|scope| {
        let shutdown = scope.spawn(|| engine.shutdown());
        while !lock(&engine.wiring.completion.entries).is_empty() {
            thread::yield_now();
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
    for kind in [QueueKind::Cpu, QueueKind::Gpu, QueueKind::Shared] {
        assert!(engine.wiring.ops_queue(kind).is_empty());
    }
    drop(engine);
    drop(store);
    let _ = fs::remove_dir_all(dir);
}
