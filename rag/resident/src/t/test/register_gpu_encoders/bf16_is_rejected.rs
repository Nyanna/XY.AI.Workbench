use crate::a::d_type::DType;
use crate::a::lock::lock;
use crate::t::register_gpu_encoders::register_gpu_encoders;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::real_gpu::real_gpu;

#[test]
fn bf16_is_rejected() {
    let (_shared, manager) = real_gpu();
    let sub = manager.subengine(0).expect("device 0 is usable");
    let refused = register_gpu_encoders(&sub, &e5_model(), &e5_descriptor(), &[DType::BF16]);
    assert!(refused.is_err());
    assert!(lock(&sub.models).is_empty());
}
