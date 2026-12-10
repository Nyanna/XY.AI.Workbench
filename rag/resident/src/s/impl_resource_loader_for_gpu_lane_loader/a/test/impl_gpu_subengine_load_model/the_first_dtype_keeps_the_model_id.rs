use crate::a::d_type::DType;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::a::lock::lock;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::real_gpu::real_gpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::register_gpu_encoders::register_gpu_encoders::register_gpu_encoders;
use std::clone::Clone;

#[test]
fn the_first_dtype_keeps_the_model_id() {
    let (_shared, manager) = real_gpu();
    let sub = manager.subengine(0).expect("device 0 is usable");
    let model = e5_model();
    let encoders =
        register_gpu_encoders(&sub, &model, &e5_descriptor(), &[DType::F16, DType::F32, DType::F16]).unwrap();
    let second = ModelId(format!("{model}@F32"));
    assert_eq!(encoders, vec![(DType::F16, model.clone()), (DType::F32, second.clone())]);
    let models = lock(&sub.models);
    assert!(models.contains_key(&model));
    assert!(models.contains_key(&second));
    assert_eq!(models.len(), 2);
}
