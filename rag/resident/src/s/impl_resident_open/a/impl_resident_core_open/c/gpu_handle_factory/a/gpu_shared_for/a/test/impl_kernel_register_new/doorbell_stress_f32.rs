use crate::a::d_type::DType;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::stress::stress;

#[test]
    fn doorbell_stress_f32() {
        stress::<384>(DType::F32, 300);
    }
