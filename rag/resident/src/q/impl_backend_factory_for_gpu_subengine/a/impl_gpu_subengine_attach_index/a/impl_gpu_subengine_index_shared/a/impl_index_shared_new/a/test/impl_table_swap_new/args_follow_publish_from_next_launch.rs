use crate::b::launch_args::LaunchArgs;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
use crate::a::root_sentinel::ROOT_SENTINEL;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::g::table_swap::TableSwap;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
use crate::a::lock::lock;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish::publish;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_launch::setupLaunch;
use std::default::Default;
use std::ops::Index;

#[test]
fn args_follow_publish_from_next_launch() {
    let s = setupLaunch();
    let lane = RecordingLane::default();
    let key = key_of("op");
    let item = vec![];
    let before = s.launcher.launch(LaunchMode::Direct, &key, &lane, &item).unwrap();
    assert_eq!(before.args.root, ROOT_SENTINEL);
    let epoch = publish(&s.swap);
    let after = s.launcher.launch(LaunchMode::Direct, &key, &lane, &item).unwrap();
    assert_eq!(after.args.epoch, epoch);
    assert_eq!(after.args.root, s.swap.root_value());
    assert_ne!(after.args.root, ROOT_SENTINEL);
    let epoch2 = publish(&s.swap);
    let latest = s.launcher.launch(LaunchMode::Direct, &key, &lane, &item).unwrap();
    assert_eq!(latest.args.epoch, epoch2);
    assert_eq!(latest.args.root, s.swap.root_value());
    let calls = lock(&lane.calls);
    assert_eq!(calls[0].1, before.args);
    assert_eq!(calls[1].1, after.args);
    assert_eq!(calls[2].1, latest.args);
}
