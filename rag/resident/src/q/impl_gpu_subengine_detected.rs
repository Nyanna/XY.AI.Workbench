use crate::d::detected_capabilities::DetectedCapabilities;
use crate::p::gpu_subengine::GpuSubengine;

impl GpuSubengine {
    pub(crate) fn detected(&self) -> &DetectedCapabilities {
        &self.detected
    }
}
