use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::scenario::scenario;

#[test]
    fn real_launch_model_dim_f16() {
        scenario::<384>(DType::F16);
    }
