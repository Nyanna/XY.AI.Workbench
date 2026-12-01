use crate::k::impl_resource_exec_for_lane_resource::b::impl_lane_resource_launch::a::impl_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_gpu::submitGpu;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;
use std::sync::atomic::Ordering;
use std::thread;

#[test]
fn fire_works_on_another_thread() {
    let (gc, count) = tracker();
    let (cb, _ctl) = submitGpu(&gc, 9);
    thread::spawn(move || cb.fire()).join().unwrap();
    assert_eq!(count.load(Ordering::SeqCst), 1);
    assert_eq!(gc.poll().len(), 1);
}
