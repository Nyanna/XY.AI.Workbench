use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::lock_probe::LockProbe;
use crate::a::reader_id::ReaderId;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::g::table_swap::TableSwap;
use crate::d::warm_up::WarmUp;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
use crate::a::lock::lock;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::make_swap::make_swap;
use std::clone::Clone;
use std::default::Default;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

#[test]
fn warm_up_runs_without_held_lock() {
    let swap = make_swap();
    let reader = swap.register_reader();
    let cell = Arc::new(Mutex::new(None));
    let probe = Arc::new(LockProbe {
        launcher: Arc::clone(&cell),
        observed_warm: AtomicBool::new(false),
        reached: AtomicBool::new(false),
    });
    let launcher = Arc::new(
        Launcher::new(swap, reader, Arc::clone(&probe) as Arc<dyn WarmUp>),
    );
    *lock(&cell) = Some(Arc::clone(&launcher));
    let lane = RecordingLane::default();
    let key = key_of("op");
    launcher.launch(LaunchMode::Direct, &key, &lane, &vec![]).unwrap();
    assert!(probe.reached.load(Ordering::SeqCst));
    assert!(! probe.observed_warm.load(Ordering::SeqCst));
    assert!(launcher.is_warm(& key));
    *lock(&cell) = None;
}
