use crate::a::d_type::DType;
use crate::a::lane_kind::LaneKind;
use crate::c::launch_key::LaunchKey;
use crate::b::region_handle::RegionHandle;
use crate::a::shape_class::ShapeClass;
use crate::a::variant::Variant;
use std::default::Default;
use crate::a::lane_kind::LaneKind::Query;

#[test]
fn key_uses_shape_class_of_extent() {
    let a = LaunchKey::new(
        "op",
        5,
        &[],
        DType::F32,
        Variant::default(),
        Query,
    );
    let b = LaunchKey::new(
        "op",
        8,
        &[],
        DType::F32,
        Variant::default(),
        Query,
    );
    let c = LaunchKey::new(
        "op",
        9,
        &[],
        DType::F32,
        Variant::default(),
        Query,
    );
    assert_eq!(a, b);
    assert_ne!(b, c);
    assert_eq!(a.shape.get(), 8);
}
