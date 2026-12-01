use crate::a::d_type::DType;
use crate::a::lane_kind::LaneKind;
use crate::c::launch_key::LaunchKey;
use crate::b::region_handle::RegionHandle;
use crate::a::variant::Variant;
#[cfg(test)]
use crate::q::impl_backend_factory_for_gpu_subengine::a::impl_gpu_subengine_attach_index::a::impl_gpu_subengine_index_shared::a::impl_index_shared_new::a::impl_table_swap_new::tests::handle_launch::handleLaunch;
use std::default::Default;
use std::ops::Fn;

#[test]
fn region_order_is_significant() {
    let new = |regions: &[RegionHandle]| {
        LaunchKey::new(
            "op",
            10,
            regions,
            DType::F32,
            Variant::default(),
            LaneKind::Query,
        )
    };
    let a = handleLaunch(0, 1);
    let b = handleLaunch(64, 1);
    assert_ne!(new(& [a, b]), new(& [b, a]));
    assert_eq!(new(& [a, b]).regions, vec![a, b]);
}
