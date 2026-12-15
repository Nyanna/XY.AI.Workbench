use crate::a::d_type_d::DTypeD;
use crate::a::lane_kind::LaneKind;
use crate::a::variant::Variant;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

/// Chosen compute path. Produced only by the sub-engine's own `PathPolicy`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ComputePath {
    /// Name in the kernel register.
    pub(crate) kernel: String,
    pub(crate) dtype: DTypeD,
    pub(crate) variant: Variant,
    /// Lane that must run the path.
    pub(crate) lane: LaneKind,
}
