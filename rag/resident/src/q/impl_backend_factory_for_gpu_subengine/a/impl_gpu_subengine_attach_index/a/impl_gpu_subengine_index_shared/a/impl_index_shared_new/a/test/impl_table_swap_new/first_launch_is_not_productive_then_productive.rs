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

#[test]
fn first_launch_is_not_productive_then_productive() {
    let s = setupLaunch();
    let lane = RecordingLane::default();
    let key = key_of("op");
    let item = vec![1u8, 2];
    assert!(! s.launcher.is_warm(& key));
    let first = s.launcher.launch(LaunchMode::Direct, &key, &lane, &item).unwrap();
    assert!(! first.productive);
    assert!(s.launcher.is_warm(& key));
    let second = s.launcher.launch(LaunchMode::Direct, &key, &lane, &item).unwrap();
    assert!(second.productive);
    assert_eq!(lane.count(), 2);
}
