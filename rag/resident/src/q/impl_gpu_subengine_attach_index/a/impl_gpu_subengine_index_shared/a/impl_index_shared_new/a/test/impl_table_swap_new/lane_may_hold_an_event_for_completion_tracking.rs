use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
use crate::c::mock_event_control::MockEventControl;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_launch::setupLaunch;
use std::default::Default;
use std::option::Option::Some;
use std::result::Result::Ok;
use crate::a::launch_mode::LaunchMode::Direct;

#[test]
fn lane_may_hold_an_event_for_completion_tracking() {
    let (event, control) = Event::mock();
    let lane = RecordingLane {
        event: Some(event),
        ..RecordingLane::default()
    };
    let s = setupLaunch();
    s.launcher.launch(Direct, &key_of("op"), &lane, &vec![]).unwrap();
    control.complete();
    assert_eq!(lane.event.as_ref().unwrap().is_complete(), Ok(true));
}
