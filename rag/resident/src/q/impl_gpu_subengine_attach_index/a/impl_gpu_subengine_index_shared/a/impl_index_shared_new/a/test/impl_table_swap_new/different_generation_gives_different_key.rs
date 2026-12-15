use crate::a::d_type::DTypeD;
use crate::a::lane_kind::LaneKind;
use crate::c::launch_key::LaunchKey;
use crate::b::region_handle::RegionHandle;
use crate::a::variant::Variant;
use crate::q::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::handle_launch::handleLaunch;
use std::default::Default;
use std::ops::Fn;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn different_generation_gives_different_key() {
    let new = |generation| {
        LaunchKey::new(
            "op",
            10,
            &[handleLaunch(0, generation)],
            DTypeD::F32,
            Variant::default(),
            Query,
        )
    };
    assert_ne!(new(1), new(2));
    assert_eq!(new(1), new(1));
}
