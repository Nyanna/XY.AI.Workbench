use crate::a::d_type_d::DTypeD;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::stress::stress;

#[test]
    fn doorbell_stress_f32() {
        stress::<384>(DTypeD::F32, 300);
    }
