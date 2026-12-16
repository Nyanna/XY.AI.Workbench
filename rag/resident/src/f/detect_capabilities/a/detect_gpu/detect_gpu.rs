use crate::c::capability_set::CapabilitySet;
use crate::a::compute_capability::ComputeCapability;
use crate::a::detect_error::DetectError;
use crate::b::gpu_probe::GpuProbe;
use crate::f::detect_capabilities::a::detect_gpu::a::gpu_capabilities::gpu_capabilities;
use crate::f::detect_capabilities::a::detect_gpu::a::has_tensor_cores::has_tensor_cores;
use crate::a::detect_error::DetectError::NoDeviceContext;
use crate::a::detect_error::DetectError::NoGpuSupport;
use log::info;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn detect_gpu(gpu: Option<&dyn GpuProbe>) -> Result<CapabilitySet, DetectError> {
    let probe = gpu.ok_or(NoGpuSupport)?;
    let cc = probe
        .compute_capability()
        .ok_or(NoDeviceContext)?;
    let name = probe.device_name();
    info!(
        "tensor cores: {} cc={}.{} name={}",
        if has_tensor_cores(cc, name.as_deref()) {
            "yes"
        } else {
            "no"
        },
        cc.major,
        cc.minor,
        name.as_deref().unwrap_or("unknown")
    );
    Ok(gpu_capabilities(cc))
}
