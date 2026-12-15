use crate::a::d_type_d::DTypeD;
use crate::k::impl_cpu_subengine_evict_expired::a::impl_cpu_kernel_register_evict_expired::a::kernel_resource_key::kernel_resource_key;

#[test]
fn kernel_resource_key_names_kernel_and_dtype() {
    assert_eq!(kernel_resource_key("score_dot", DTypeD::F32), "kernel:score_dot:F32");
    assert_eq!(kernel_resource_key("score_negl2", DTypeD::F16), "kernel:score_negl2:F16");
}
