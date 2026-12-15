use crate::a::device_handle::DeviceHandle;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_error_fn::config_error;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::invalid_text::invalid_text;
use crate::a::device_handle::DeviceHandle::CpuHandle;
use crate::a::device_handle::DeviceHandle::GpuHandle;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::lane_kind::LaneKind::Update;

#[test]
fn rejects_foreign_and_duplicate_lanes() {
    let mut cfg = configSubengine("x", CpuHandle);
    cfg.lanes.push(LaneConfig::preset(Update, GpuHandle(0)));
    assert!(invalid_text(config_error(cfg)).contains("configured for device"));
    let mut cfg = configSubengine("x", CpuHandle);
    cfg.lanes.push(LaneConfig::preset(Query, CpuHandle));
    assert!(invalid_text(config_error(cfg)).contains("twice"));
}
