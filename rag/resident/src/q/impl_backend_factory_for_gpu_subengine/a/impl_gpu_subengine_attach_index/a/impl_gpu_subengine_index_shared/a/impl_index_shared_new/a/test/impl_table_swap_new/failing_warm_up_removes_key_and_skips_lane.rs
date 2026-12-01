#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::counting_warm_up::CountingWarmUp;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::d::warm_up::WarmUp;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_with::setup_with;
use std::clone::Clone;
use std::default::Default;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn failing_warm_up_removes_key_and_skips_lane() {
    let warm = Arc::new(CountingWarmUp::default());
    warm.fail.store(true, Ordering::SeqCst);
    let s = setup_with(Arc::clone(&warm) as Arc<dyn WarmUp>);
    let lane = RecordingLane::default();
    let key = key_of("op");
    let err = s.launcher.launch(LaunchMode::Direct, &key, &lane, &vec![]).unwrap_err();
    assert_eq!(err, LaunchError::WarmUp("warm boom".to_string()));
    assert_eq!(lane.count(), 0);
    assert!(! s.launcher.is_warm(& key));
    warm.fail.store(false, Ordering::SeqCst);
    let report = s.launcher.launch(LaunchMode::Direct, &key, &lane, &vec![]).unwrap();
    assert!(! report.productive);
    assert_eq!(warm.calls.load(Ordering::SeqCst), 2);
    assert_eq!(lane.count(), 1);
}
