use crate::a::d_type_d::DTypeD;
use crate::a::lane_kind::LaneKind;
use crate::b::region_handle::RegionHandle;
use crate::a::shape_class::ShapeClass;
use crate::a::variant::Variant;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;
use std::vec::Vec;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct LaunchKey {
    pub(crate) operation: String,
    pub(crate) shape: ShapeClass,
    pub(crate) regions: Vec<RegionHandle>,
    pub(crate) dtype: DTypeD,
    pub(crate) variant: Variant,
    pub(crate) lane_class: LaneKind,
}
