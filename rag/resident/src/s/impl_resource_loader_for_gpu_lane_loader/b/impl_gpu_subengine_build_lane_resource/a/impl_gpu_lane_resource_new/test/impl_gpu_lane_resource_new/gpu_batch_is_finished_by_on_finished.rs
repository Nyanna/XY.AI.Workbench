use crate::a::batch_limit::BatchLimit;
use crate::b::event_error::EventError;
use crate::f::finished_lane::FinishedLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::fx_lane::FxLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::a::launch::Launch;
use crate::d::queue::Queue;
use crate::e::resource_exec::ResourceExec;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_meta_lane::TestMetaLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_payload::TestPayload;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::test_runner::TestRunner;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::entry_lane::entryLane;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::impl_gpu_lane_resource_new::tests::gpu_fx::gpu_fx;
use std::clone::Clone;
use std::ops::Index;
use std::option::Option::Some;
use std::sync::atomic::Ordering;

#[test]
fn gpu_batch_is_finished_by_on_finished() {
    let (fx, done, _) = gpu_fx(BatchLimit::Tasks(2), TestRunner::new(Launch::Pending));
    let t1 = entryLane(&fx.own, 1, Some("a"), &[3]);
    let t2 = entryLane(&fx.own, 2, Some("a"), &[3]);
    fx.exec_own();
    let completion = fx.completion.clone().unwrap();
    assert_eq!(completion.in_flight(), 1);
    assert_eq!(fx.res.idle_lanes(), 0);
    assert!(! fx.res.has_capacity());
    assert_eq!(t1.state(), StateQueue::Running);
    assert_eq!(t2.state(), StateQueue::Running);
    assert!(fx.runner.collects.lock().unwrap().is_empty());
    assert_eq!(fx.wakes.load(Ordering::SeqCst), 0);
    assert!(completion.poll().is_empty());
    done.store(true, Ordering::SeqCst);
    let mut finished = completion.poll();
    assert_eq!(finished.len(), 1);
    assert!(fx.res.on_finished(finished.remove(0)).is_ok());
    let collects = fx.runner.collects.lock().unwrap().clone();
    assert_eq!(collects.len(), 1);
    assert_eq!(collects[0].0, vec![1, 2]);
    assert!(collects[0].1.is_ok());
    assert_eq!(t1.state(), StateQueue::Succeeded);
    assert_eq!(t2.state(), StateQueue::Succeeded);
    assert_eq!(fx.res.idle_lanes(), 1);
    assert_eq!(fx.wakes.load(Ordering::SeqCst), 1);
    assert_eq!(completion.in_flight(), 0);
}
