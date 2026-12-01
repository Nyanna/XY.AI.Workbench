use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
use crate::d::phases::Phases;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_launch::setupLaunch;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;
use std::thread;

#[test]
fn poisoned_seen_lock_is_taken_over() {
    let s = setupLaunch();
    let launcher = Arc::new(s.launcher);
    let poisoner = Arc::clone(&launcher);
    let _ = thread::spawn(move || {
            let _guard = poisoner.seen.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert!(launcher.seen.is_poisoned());
    let lane = RecordingLane::default();
    let key = key_of("op");
    let report = launcher.launch(LaunchMode::Direct, &key, &lane, &vec![]).unwrap();
    assert!(! report.productive);
    assert!(launcher.is_warm(& key));
}
