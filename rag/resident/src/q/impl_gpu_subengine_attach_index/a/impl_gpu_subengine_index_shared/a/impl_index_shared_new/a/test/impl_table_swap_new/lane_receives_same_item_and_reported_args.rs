use crate::b::launch_args::LaunchArgs;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::g::table_swap::TableSwap;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::key_of::key_of;
use crate::a::lock::lock;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::publish::publish;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_launch::setupLaunch;
use std::default::Default;
use std::ops::Index;
use std::vec::Vec;
use crate::a::launch_mode::LaunchMode::Direct;

#[test]
fn lane_receives_same_item_and_reported_args() {
    let s = setupLaunch();
    publish(&s.swap);
    let lane = RecordingLane::default();
    let item = vec![7u8; 4];
    let report = s
        .launcher
        .launch(Direct, &key_of("op"), &lane, &item)
        .unwrap();
    let calls = lock(&lane.calls);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].0, & item as * const Vec < u8 > as usize);
    assert_eq!(calls[0].1, report.args);
}
