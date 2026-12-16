use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::d_type_d::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::a::lane_kind::LaneKind;
use crate::a::name::Name;
use crate::f::path_policy::PathPolicy;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::variant::Variant;
use crate::c::fp16::fp16;
use crate::c::fp32_fn::fp32;
use crate::c::operands::operands;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl PathPolicy for Fp16FirstPolicy {
    fn select(
        &self,
        req: &ResourceRequirements,
        caps: &CapabilitySet,
        device: DeviceHandle,
    ) -> Option<ComputePath> {
        if device.kind() != DeviceKind::Gpu {
            return None;
        }
        let kernel = self.kernel_names.get(&req.kind())?.clone();
        let half = self.default_dtype == DTypeD::F16
            && caps.contains(&crate::c::operands::operands(), &crate::c::fp16::fp16())
            && !demands_fp32_only(req);
        let dtype = if half {
            DTypeD::F16
        } else if caps.contains(&crate::c::operands::operands(), &crate::c::fp32_fn::fp32()) {
            DTypeD::F32
        } else {
            return None;
        };
        Some(ComputePath {
            kernel,
            dtype,
            variant: Variant::default(),
            lane: LaneKind::Query,
        })
    }
}

/// The requirements accept fp32 operands only.
fn demands_fp32_only(req: &ResourceRequirements) -> bool {
    let caps = req.capabilities();
    caps.contains(&crate::c::operands::operands(), &crate::c::fp32_fn::fp32())
        && !caps.contains(&crate::c::operands::operands(), &crate::c::fp16::fp16())
}
