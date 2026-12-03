use crate::t::register_gpu_encoders::register_gpu_encoders;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::real_gpu::real_gpu;

#[test]
fn without_dtypes_the_device_compute_dtype_is_used() {
    let (_shared, manager) = real_gpu();
    let sub = manager.subengine(0).expect("device 0 is usable");
    let encoders = register_gpu_encoders(&sub, &e5_model(), &e5_descriptor(), &[]).unwrap();
    assert_eq!(encoders, vec![(sub.compute_dtype(), e5_model())]);
}
