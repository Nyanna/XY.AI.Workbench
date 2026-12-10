use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::a::impl_gpu_lane_resource_new::a::impl_load_meter_new::a::default_alpha::DEFAULT_ALPHA;
use crate::a::device_handle::DeviceHandle;
use crate::b::load_meter::LoadMeter;
use crate::a::resource_kind::ResourceKind;

impl LoadMeter {
    pub(crate) fn new(kind: ResourceKind, device: DeviceHandle, capacity: usize) -> Self {
        Self::with_alpha(kind, device, capacity, DEFAULT_ALPHA)
    }
}

#[cfg(test)]
#[path = "test/impl_load_meter_new.rs"]
mod tests;
