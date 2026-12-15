use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::guard_probe::GuardProbe;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::g::table_swap::TableSwap;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
use crate::a::lock::lock;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish::publish;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_launch::setupLaunch;
use std::clone::Clone;
use std::ops::Index;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::a::launch_mode::LaunchMode::Direct;

#[test]
fn guard_is_held_during_lane_call() {
    let s = setupLaunch();
    let first = publish(&s.swap);
    let probe = GuardProbe {
        swap: Arc::clone(&s.swap),
        seen_min: Mutex::new(Vec::new()),
    };
    s.launcher.launch(Direct, &key_of("op"), &probe, &()).unwrap();
    publish(&s.swap);
    assert_eq!(lock(& probe.seen_min) [0], first);
}
