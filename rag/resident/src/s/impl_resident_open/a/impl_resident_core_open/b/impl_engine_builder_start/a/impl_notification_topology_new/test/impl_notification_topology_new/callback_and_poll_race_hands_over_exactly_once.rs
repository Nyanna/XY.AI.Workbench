use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::c::mock_event_control::MockEventControl;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::submit_gpu::submitGpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::tracker_fn::tracker;
use std::clone::Clone;
use std::iter::Extend;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::thread;
use std::vec::Vec;

#[test]
fn callback_and_poll_race_hands_over_exactly_once() {
    let (gc, _) = tracker();
    let gc = Arc::new(gc);
    let n = 200u64;
    let mut callbacks = Vec::new();
    let mut ctls = Vec::new();
    for tag in 0..n {
        let (cb, ctl) = submitGpu(&gc, tag);
        callbacks.push(cb);
        ctls.push(ctl);
    }
    let firing = thread::spawn(move || {
        for cb in callbacks {
            cb.fire();
        }
        ctls
    });
    let pollers: Vec<_> = (0..3)
        .map(|_| {
            let gc = Arc::clone(&gc);
            thread::spawn(move || {
                let mut seen = Vec::new();
                while seen.len() < n as usize {
                    let got = gc.poll();
                    if got.is_empty() && gc.in_flight() == 0 {
                        break;
                    }
                    seen.extend(got.into_iter().map(|f| f.tag));
                }
                seen
            })
        })
        .collect();
    let _ctls = firing.join().unwrap();
    let mut all: Vec<u64> = pollers
        .into_iter()
        .flat_map(|h| h.join().unwrap())
        .collect();
    all.sort_unstable();
    assert_eq!(all, (0..n).collect::< Vec < _ >> ());
    assert_eq!(gc.in_flight(), 0);
}
