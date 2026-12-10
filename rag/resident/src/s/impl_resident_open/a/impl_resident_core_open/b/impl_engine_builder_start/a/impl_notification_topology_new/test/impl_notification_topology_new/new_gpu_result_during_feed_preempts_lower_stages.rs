use crate::k::impl_resource_exec_for_gpu_lane_resource::a::impl_gpu_lane_resource_launch::a::impl_gpu_lane_resource_park::a::completion_callback::CompletionCallback;
use crate::a::device_handle::DeviceHandle;
use crate::d::event::Event;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::fixture_worker::FixtureWorker;
use crate::g::gpu_completion::GpuCompletion;
use crate::g::iteration_outcome::IterationOutcome;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::c::mock_event_control::MockEventControl;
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
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_notification_topology_new::impl_notification_topology_new::tests::outcome_fn::outcome;
use std::boxed::Box;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::time::Instant;

#[test]
fn new_gpu_result_during_feed_preempts_lower_stages() {
    let log = new_logWorker();
    let gc = completion();
    let (event, ctl) = Event::mock();
    let lane = Lane::new(LaneConfig::preset(LaneKind::Query, DeviceHandle::Cpu), None);
    let cb = gc.submit(lane, event, 9);
    let mut ctl = Some(ctl);
    let mut cb = Some(cb);
    let gfeed = ScriptedFeed {
        name: "g",
        log: Arc::clone(&log),
        script: vec![outcome(1)],
        calls: Arc::new(AtomicUsize::new(0)),
        on_call: Some(
            Box::new(move || {
                if let Some(c) = ctl.take() {
                    c.complete();
                }
                if let Some(cb) = cb.take() {
                    cb.fire();
                }
            }),
        ),
    };
    let (c, _) = ScriptedFeed::boxed("c", &log, &[1]);
    let mut f = fixtureWorker(Arc::clone(&gc), &log, vec![Box::new(gfeed)], vec![c], 0);
    assert_eq!(f.worker.run_once(Instant::now()), Some(StageWorker::GpuFeed));
    assert_eq!(f.worker.run_once(Instant::now()), Some(StageWorker::GpuResults));
    assert_eq!(f.worker.run_once(Instant::now()), Some(StageWorker::CpuFeed));
    assert_eq!(f.worker.run_once(Instant::now()), None);
}
