use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::counting_warm_up::CountingWarmUp;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::d::warm_up::WarmUp;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_with::setup_with;
use std::clone::Clone;
use std::default::Default;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use crate::a::launch_mode::LaunchMode::Persistent;

#[test]
fn persistent_is_rejected_without_side_effects() {
    let warm = Arc::new(CountingWarmUp::default());
    let s = setup_with(Arc::clone(&warm) as Arc<dyn WarmUp>);
    let lane = RecordingLane::default();
    let key = key_of("op");
    let err = s
        .launcher
        .launch(Persistent, &key, &lane, &vec![1u8])
        .unwrap_err();
    assert_eq!(
        err, LaunchError::NotAvailable { mode : LaunchMode::Persistent, reason :
        "Persistent-Modus ist nicht aktiviert".to_string(), }
    );
    assert_eq!(
        err.to_string(), "nicht verfügbar: Persistent-Modus ist nicht aktiviert"
    );
    assert_eq!(lane.count(), 0);
    assert_eq!(warm.calls.load(Ordering::SeqCst), 0);
    assert!(! s.launcher.is_warm(& key));
}
