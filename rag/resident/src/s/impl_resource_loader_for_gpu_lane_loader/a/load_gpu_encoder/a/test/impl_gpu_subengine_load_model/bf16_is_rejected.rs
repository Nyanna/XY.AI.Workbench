use crate::a::d_type_d::DTypeD;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::a::lock::lock;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::real_gpu::real_gpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::register_gpu_encoders::register_gpu_encoders::register_gpu_encoders;

#[test]
fn bf16_is_rejected() {
    let (_shared, manager) = real_gpu();
    let sub = manager.subengine(0).expect("device 0 is usable");
    let refused = register_gpu_encoders(&sub, &e5_model(), &e5_descriptor(), &[DTypeD::BF16]);
    assert!(refused.is_err());
    assert!(lock(&sub.models).is_empty());
}
