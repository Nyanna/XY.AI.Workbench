use crate::a::batch_limit::BatchLimit;
use crate::a::launch::Launch;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::entry_lane::entryLane;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::gpu_fx::gpu_fx;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::test_runner::TestRunner;
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::wait_until_lane::wait_untilLane;
use std::sync::atomic::Ordering;
use std::thread;

#[test]
fn gpu_shutdown_waits_before_abandoning_claims() {
    let (fx, done, _) = gpu_fx(BatchLimit::Tasks(1), TestRunner::new(Launch::Pending));
    let ticket = entryLane(&fx.own, 1, Some("a"), &[]);
    fx.exec_own();
    let completion = fx.completion.as_ref().unwrap();
    assert_eq!(completion.entries.lock().unwrap().len(), 1);
    thread::scope(|scope| {
        let shutdown = scope.spawn(|| {
            let lanes = completion.drain();
            for lane in lanes {
                assert_eq!(fx.res.abort_in_flight(lane).ok().unwrap().len(), 1);
            }
        });
        wait_untilLane(|| completion.entries.lock().unwrap().is_empty());
        assert_eq!(ticket.state(), StateQueue::Running);
        assert_eq!(fx.res.idle_lanes(), 0);
        assert!(!shutdown.is_finished());
        done.store(true, Ordering::SeqCst);
        shutdown.join().unwrap();
    });
    assert_eq!(ticket.state(), StateQueue::Abandoned);
    assert_eq!(fx.res.idle_lanes(), 1);
    assert!(fx.runner.collects.lock().unwrap().is_empty());
}
