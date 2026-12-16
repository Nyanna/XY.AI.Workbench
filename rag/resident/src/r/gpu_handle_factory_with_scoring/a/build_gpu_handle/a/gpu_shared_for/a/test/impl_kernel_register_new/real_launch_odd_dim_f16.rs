use crate::a::d_type_d::DTypeD;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::scenario::scenario;

#[test]
    fn real_launch_odd_dim_f16() {
        scenario::<37>(DTypeD::F16);
    }
