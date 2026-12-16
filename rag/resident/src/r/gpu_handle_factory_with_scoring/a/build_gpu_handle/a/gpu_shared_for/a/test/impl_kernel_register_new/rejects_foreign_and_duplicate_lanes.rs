use crate::b::lane_config::LaneConfig;
use crate::d::subengine_config::SubengineConfig;
use crate::b::subengine_error::SubengineError;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_subengine::configSubengine;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::config_error_fn::config_error;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::invalid_text::invalid_text;
use crate::a::device_handle::DeviceHandle::Cpu;
use crate::a::device_handle::DeviceHandle::Gpu;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::lane_kind::LaneKind::Update;

#[test]
fn rejects_foreign_and_duplicate_lanes() {
    let mut cfg = configSubengine("x", Cpu);
    cfg.lanes.push(LaneConfig::preset(Update, Gpu(0)));
    assert!(invalid_text(config_error(cfg)).contains("configured for device"));
    let mut cfg = configSubengine("x", Cpu);
    cfg.lanes.push(LaneConfig::preset(Query, Cpu));
    assert!(invalid_text(config_error(cfg)).contains("twice"));
}
