use crate::c::capability_set::CapabilitySet;
use crate::a::device_handle::DeviceHandle;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::queue_kind::QueueKind;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_error_fn::config_error;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::invalid_text::invalid_text;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::own_caps::own_caps;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::shared_caps::shared_caps;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::queue_kind::QueueKind::Shared;

#[test]
fn first_configuration_error_wins() {
    let mut cfg = configSubengine("", CpuHandle);
    cfg.own_queue = Shared;
    cfg.lanes.push(LaneConfig::preset(Query, CpuHandle));
    assert!(invalid_text(config_error(cfg)).contains("own queue"));
    let mut cfg = configSubengine("", CpuHandle);
    cfg.own_capabilities = shared_caps();
    cfg.shared_capabilities = own_caps();
    cfg.lanes.push(LaneConfig::preset(Query, CpuHandle));
    assert!(invalid_text(config_error(cfg)).contains("shared"));
    let mut cfg = configSubengine("", CpuHandle);
    cfg.lanes.push(LaneConfig::preset(Query, CpuHandle));
    assert!(invalid_text(config_error(cfg)).contains("twice"));
}
