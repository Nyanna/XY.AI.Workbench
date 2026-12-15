use crate::a::batch_limit::BatchLimit;
use crate::f::entry_gpu::EntryGpu;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::a::launch::Launch;
use crate::d::queue::Queue;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gpu_fx::gpu_fx;
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::wait_until_lane::wait_untilLane;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use std::thread;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::launch::Launch::Pending;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn gpu_shutdown_waits_before_abandoning_claims() {
    let (fx, done, _) = gpu_fx(Tasks(1), TestRunner::new(Pending));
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
        done.store(true, SeqCst);
        shutdown.join().unwrap();
    });
    assert_eq!(ticket.state(), StateQueue::Abandoned);
    assert_eq!(fx.res.idle_lanes(), 1);
    assert!(fx.runner.collects.lock().unwrap().is_empty());
}
