use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::d::subengine_config::SubengineConfig;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::all_offers::all_offers;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::own_caps::own_caps;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::shared_caps::shared_caps;
use std::string::ToString;

pub(crate) fn configSubengine(name: &str, device: DeviceHandle) -> SubengineConfig {
    SubengineConfig {
        name: name.to_string(),
        device,
        own_queue: match device {
            DeviceHandle::Cpu => QueueKind::Cpu,
            DeviceHandle::Gpu(_) => QueueKind::Gpu,
        },
        own_capabilities: own_caps(),
        shared_capabilities: shared_caps(),
        offers: all_offers(),
        lanes: vec![
            LaneConfig::preset(LaneKind::Query, device),
            LaneConfig::preset(LaneKind::Insert, device),
        ],
    }
}
