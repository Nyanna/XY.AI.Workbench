use crate::b::compute_path::ComputePath;
use crate::a::d_type::DType;
use crate::a::lane_kind::LaneKind;
use crate::a::variant::Variant;
use std::default::Default;
use std::string::ToString;
use crate::a::lane_kind::LaneKind::Query;

pub(crate) fn scorer_path() -> ComputePath {
    ComputePath {
        kernel: "test_kernel".to_string(),
        dtype: DType::F32,
        variant: Variant::default(),
        lane: Query,
    }
}
