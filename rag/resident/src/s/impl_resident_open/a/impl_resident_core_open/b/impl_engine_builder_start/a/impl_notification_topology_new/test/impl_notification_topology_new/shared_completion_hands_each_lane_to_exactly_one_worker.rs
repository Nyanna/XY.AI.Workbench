use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::scripted_expand::ScriptedExpand;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::completion::completion;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::new_log_worker::new_logWorker;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_worker::submitWorker;
use std::boxed::Box;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::thread;
use std::vec::Vec;

#[test]
fn shared_completion_hands_each_lane_to_exactly_one_worker() {
    let gc = completion();
    const LANES: u64 = 64;
    for tag in 0..LANES {
        submitWorker(&gc, tag).complete();
    }
    let seen = Arc::new(Mutex::new(Vec::new()));
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let gc = Arc::clone(&gc);
            let seen = Arc::clone(&seen);
            thread::spawn(move || {
                let mut worker = WorkerLoop::new(
                    gc,
                    Box::new(move |f| seen.lock().unwrap().push(f.tag)),
                    vec![],
                    vec![],
                    Box::new(ScriptedExpand {
                        log: new_logWorker(),
                        remaining: 0,
                        calls: Arc::new(AtomicUsize::new(0)),
                    }),
                );
                worker.run_until_idle().gpu_results
            })
        })
        .collect();
    let total: usize = threads.into_iter().map(|t| t.join().unwrap()).sum();
    assert_eq!(total, LANES as usize);
    let mut tags = seen.lock().unwrap().clone();
    tags.sort_unstable();
    assert_eq!(tags, (0..LANES).collect::< Vec < _ >> ());
}
