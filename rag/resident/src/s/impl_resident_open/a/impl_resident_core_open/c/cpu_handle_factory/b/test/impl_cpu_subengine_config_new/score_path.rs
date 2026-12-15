use crate::b::compute_path::ComputePath;
use crate::a::d_type::DTypeD;
use crate::a::lane_kind::LaneKind;
use crate::a::variant::Variant;
use std::option::Option::None;
use std::string::ToString;
use crate::a::lane_kind::LaneKind::Query;

pub(crate) fn score_path() -> ComputePath {
    ComputePath {
        kernel: "score_dot".to_string(),
        dtype: DTypeD::F32,
        variant: Variant { dim: None, tile: None },
        lane: Query,
    }
}
