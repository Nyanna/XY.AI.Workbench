use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_launch::setupLaunch;
use std::default::Default;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn lane_error_becomes_kernel_error_without_retry() {
    let s = setupLaunch();
    let lane = RecordingLane {
        fail: Some("lane exploded".to_string()),
        ..RecordingLane::default()
    };
    let err = s
        .launcher
        .launch(LaunchMode::Direct, &key_of("op"), &lane, &vec![])
        .unwrap_err();
    assert_eq!(err, LaunchError::Kernel("lane exploded".to_string()));
    assert!(err.to_string().contains("lane exploded"));
    assert_eq!(lane.count(), 1);
}
