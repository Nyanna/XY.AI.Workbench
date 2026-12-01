use crate::a::d_type::DType;
use crate::a::lane_kind::LaneKind;
use crate::d::launch_error::LaunchError;
use crate::c::launch_key::LaunchKey;
use crate::a::launch_mode::LaunchMode;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;
use crate::h::launcher::Launcher;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::recording_lane::RecordingLane;
use crate::b::region_handle::RegionHandle;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup::Setup;
use crate::a::variant::Variant;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::handle_launch::handleLaunch;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::setup_launch::setupLaunch;
use std::default::Default;
use std::ops::Fn;

#[test]
fn new_generation_key_warms_up_again() {
    let s = setupLaunch();
    let lane = RecordingLane::default();
    let key = |generation| {
        LaunchKey::new(
            "op",
            10,
            &[handleLaunch(0, generation)],
            DType::F32,
            Variant::default(),
            LaneKind::Query,
        )
    };
    assert!(
        ! s.launcher.launch(LaunchMode::Direct, & key(1), & lane, & vec![]).unwrap()
        .productive
    );
    assert!(
        ! s.launcher.launch(LaunchMode::Direct, & key(2), & lane, & vec![]).unwrap()
        .productive
    );
    assert!(
        s.launcher.launch(LaunchMode::Direct, & key(2), & lane, & vec![]).unwrap()
        .productive
    );
}
