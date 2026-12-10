#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::scripted_feed::ScriptedFeed;
use crate::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::completion::completion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker_fn::fixtureWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::new_log_worker::new_logWorker;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Instant;
use std::vec::Vec;

#[test]
fn inits_idle_and_evicted_alone_are_not_progress() {
    let log = new_logWorker();
    let calls = Arc::new(AtomicUsize::new(0));
    let noisy = ScriptedFeed {
        name: "n",
        log: Arc::clone(&log),
        script: vec![
            IterationOutcome { claimed : 0, inits_started : 3, idle : Vec::new(), evicted
            : Vec::new(), }
        ],
        calls: Arc::clone(&calls),
        on_call: None,
    };
    let mut f = fixtureWorker(completion(), &log, vec![Box::new(noisy)], vec![], 0);
    assert_eq!(f.worker.run_once(Instant::now()), None);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
