use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::resource_kind::ResourceKind;
use crate::d::subengine_config::SubengineConfig;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::all_offers::all_offers;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::own_caps::own_caps;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::a::impl_kernel_register_new::tests::shared_caps::shared_caps;
use std::string::ToString;

pub(crate) fn configSubengine(name: &str, device: DeviceHandle) -> SubengineConfig {
    SubengineConfig {
        name: name.to_string(),
        device,
        own_queue: match device {
            CpuHandle => Cpu,
            GpuHandle(_) => Gpu,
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
