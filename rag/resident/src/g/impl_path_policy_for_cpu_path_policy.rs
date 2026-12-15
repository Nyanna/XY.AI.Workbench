use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::cpu_path_policy::CpuPathPolicy;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::a::kernel_score_dot::KERNEL_SCORE_DOT;
use crate::a::lane_kind::LaneKind;
use crate::f::path_policy::PathPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::variant::Variant;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::string::ToString;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::resource_kind::ResourceKind::CrossEncoder;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;

impl PathPolicy for CpuPathPolicy {
    fn select(
        &self,
        req: &ResourceRequirements,
        _caps: &CapabilitySet,
        _device: DeviceHandle,
    ) -> Option<ComputePath> {
        let kernel = match req.kind() {
            Scorer => KERNEL_SCORE_DOT,
            Encoder | CrossEncoder => ENCODER_KERNEL,
            _ => return None,
        };
        Some(ComputePath {
            kernel: kernel.to_string(),
            dtype: DTypeD::F32,
            variant: Variant { dim: None, tile: None },
            lane: Query,
        })
    }
}

const ENCODER_KERNEL: &str = "encoder";
