use crate::d::capability_config::CapabilityConfig;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use std::ops::Deref;
use std::option::Option::Some;
use std::result::Result;
use std::sync::Arc;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::f::gpu_error::GpuError::Capability;

impl GpuSubengine {
    /// Validates, detects the capabilities and builds the core. Creates no lane, reserves no VRAM
    /// and loads nothing.
    pub(crate) fn new(
        info: GpuDeviceInfo,
        backend: Arc<dyn GpuBackendBackend>,
        shared: GpuShared,
        cfg: GpuConfig,
    ) -> Result<Arc<GpuSubengine>, GpuError> {
        cfg.validate()?;
        let probe = backend.probe(info.ordinal);
        let detected = detect_capabilities(
                Gpu(info.ordinal),
                Some(&*probe),
                &cfg.capability,
            )
            .map_err(Capability)?;
        GpuSubengine::build(info, backend, shared, cfg, detected)
    }
}
