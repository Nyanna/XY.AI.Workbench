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
fn region_order_is_significant() {
    let new = |regions: &[RegionHandle]| {
        LaunchKey::new(
            "op",
            10,
            regions,
            DTypeD::F32,
            Variant::default(),
            Query,
        )
    };
    let a = handleLaunch(0, 1);
    let b = handleLaunch(64, 1);
    assert_ne!(new(& [a, b]), new(& [b, a]));
    assert_eq!(new(& [a, b]).regions, vec![a, b]);
}
