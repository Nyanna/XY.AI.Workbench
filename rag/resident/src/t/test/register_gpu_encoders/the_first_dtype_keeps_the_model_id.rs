use crate::a::d_type::DType;
use crate::a::lock::lock;
use crate::a::model_id::ModelId;
use crate::t::register_gpu_encoders::register_gpu_encoders;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::real_gpu::real_gpu;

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
