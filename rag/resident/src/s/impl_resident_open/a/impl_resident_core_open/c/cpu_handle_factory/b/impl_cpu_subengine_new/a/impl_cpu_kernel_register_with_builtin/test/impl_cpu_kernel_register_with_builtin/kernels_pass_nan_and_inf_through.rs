use crate::b::builtin_kernel::BuiltinKernel;
use crate::a::isa::Isa;
use crate::a::metric::Metric;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::run_kernel::run_kernel;
use std::ops::Index;
use std::ops::IndexMut;
use crate::a::isa::Isa::Scalar;
use crate::a::metric::Metric::Dot;
use crate::a::metric::Metric::NegL2Sq;

#[test]
fn kernels_pass_nan_and_inf_through() {
    let kernels = [
        BuiltinKernel {
            metric: Dot,
            isa: Isa::detect(),
        },
        BuiltinKernel {
            metric: Dot,
            isa: Scalar,
        },
    ];
    for k in &kernels {
        let mut q = vec![1.0f32; 20];
        let mut row = vec![1.0f32; 20];
        assert_eq!(run_kernel(k, & q, & row, 20), vec![20.0]);
        row[5] = f32::NAN;
        assert!(run_kernel(k, & q, & row, 20) [0].is_nan());
        row[5] = f32::INFINITY;
        assert_eq!(run_kernel(k, & q, & row, 20) [0], f32::INFINITY);
        q[19] = f32::NEG_INFINITY;
        row[19] = 1.0;
        assert!(run_kernel(k, & q, & row, 20) [0].is_nan());
    }
    let negl2 = BuiltinKernel {
        metric: NegL2Sq,
        isa: Isa::detect(),
    };
    let mut row = vec![0.0f32; 12];
    row[3] = f32::INFINITY;
    assert_eq!(run_kernel(& negl2, & vec![0.0; 12], & row, 12) [0], f32::NEG_INFINITY);
    assert_eq!(run_kernel(& negl2, & vec![1.0; 12], & vec![1.0; 12], 12) [0], 0.0);
}
