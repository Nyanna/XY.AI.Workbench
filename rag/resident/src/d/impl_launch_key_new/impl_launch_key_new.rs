use crate::a::d_type_d::DTypeD;
use crate::a::lane_kind::LaneKind;
use crate::c::launch_key::LaunchKey;
use crate::b::region_handle::RegionHandle;
use crate::a::shape_class::ShapeClass;
use crate::a::variant::Variant;
use std::convert::Into;
use std::string::String;

impl LaunchKey {
    pub(crate) fn new(
        operation: impl Into<String>,
        extent: u64,
        regions: &[RegionHandle],
        dtype: DTypeD,
        variant: Variant,
        lane_class: LaneKind,
    ) -> LaunchKey {
        LaunchKey {
            operation: operation.into(),
            shape: ShapeClass::of(extent),
            regions: regions.to_vec(),
            dtype,
            variant,
            lane_class,
        }
    }
}
