use crate::b::event_error::EventError;
use crate::h::feed_step::FeedStep;
use crate::f::finished_lane::FinishedLane;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::log_worker::LogWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::scripted_expand::ScriptedExpand;
use crate::i::worker_loop::WorkerLoop;
use std::boxed::Box;
use std::clone::Clone;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) fn fixtureWorker(
    gc: Arc<GpuCompletion>,
    log: &LogWorker,
    gpu: Vec<Box<dyn FeedStep>>,
    cpu: Vec<Box<dyn FeedStep>>,
    tasks: usize,
) -> FixtureWorker {
    let handled = Arc::new(Mutex::new(Vec::new()));
    let h = Arc::clone(&handled);
    let l = Arc::clone(log);
    let expand_calls = Arc::new(AtomicUsize::new(0));
    let expand = ScriptedExpand {
        log: Arc::clone(log),
        remaining: tasks,
        calls: Arc::clone(&expand_calls),
    };
    let worker = WorkerLoop::new(
        gc,
        Box::new(move |f: FinishedLane| {
            l.lock().unwrap().push(format!("result:{}", f.tag));
            h.lock().unwrap().push((f.tag, f.result.is_ok()));
        }),
        gpu,
        cpu,
        Box::new(expand),
    );
    FixtureWorker {
        worker,
        log: Arc::clone(log),
        handled,
        expand_calls,
    }
}
