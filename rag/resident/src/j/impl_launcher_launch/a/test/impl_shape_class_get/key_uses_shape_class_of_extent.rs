use crate::a::d_type_d::DTypeD;
use crate::a::lane_kind::LaneKind;
use crate::c::launch_key::LaunchKey;
use crate::b::region_handle::RegionHandle;
use crate::a::shape_class::ShapeClass;
use crate::a::variant::Variant;
use std::default::Default;

#[test]
fn key_uses_shape_class_of_extent() {
    let a = LaunchKey::new(
        "op",
        5,
        &[],
        DTypeD::F32,
        Variant::default(),
        LaneKind::Query,
    );
    let b = LaunchKey::new(
        "op",
        8,
        &[],
        DTypeD::F32,
        Variant::default(),
        LaneKind::Query,
    );
    let c = LaunchKey::new(
        "op",
        9,
        &[],
        DTypeD::F32,
        Variant::default(),
        LaneKind::Query,
    );
    assert_eq!(a, b);
    assert_ne!(b, c);
    assert_eq!(a.shape.get(), 8);
}
