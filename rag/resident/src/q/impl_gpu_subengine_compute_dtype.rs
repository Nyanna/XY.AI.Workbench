use crate::c::capability_set::CapabilitySet;
use crate::a::d_type::DType;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::e::gpu_config::GpuConfig;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::name::Name;
use crate::c::fp16::fp16;
use crate::c::operands::operands;
use std::cmp::PartialEq;

impl GpuSubengine {
    /// F16 if configured and the capability set has fp16, otherwise F32. Never BF16.
    pub(crate) fn compute_dtype(&self) -> DType {
        let half = self
            .detected
            .capabilities
            .contains(&crate::c::operands::operands(), &crate::c::fp16::fp16());
        if self.cfg.default_dtype == DType::F16 && half {
            DType::F16
        } else {
            DType::F32
        }
    }
}
