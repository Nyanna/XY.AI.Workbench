use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::d_type::DType;
use crate::a::kernel_error::KernelError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::lcg_cpu::LcgCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::assert_close_cpu::assert_closeCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::dot_ref_cpu::dot_refCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::negl2_ref_cpu::negl2_refCpu;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::run_kernel::run_kernel;
use std::convert::AsRef;
use std::ops::Index;
use std::time::Instant;

#[test]
fn builtin_kernels_match_the_reference_for_many_dimensions() {
    let register = CpuKernelRegister::with_builtin();
    let dot = register.request_at("score_dot", DType::F32, Instant::now()).unwrap();
    let negl2 = register.request_at("score_negl2", DType::F32, Instant::now()).unwrap();
    let mut rng = LcgCpu(7);
    for dim in [
        1usize, 2, 3, 4, 7, 8, 9, 15, 16, 17, 23, 31, 32, 33, 63, 64, 65, 100, 384, 385,
    ] {
        let rows_n = 5;
        let query = rng.vector(dim);
        let rows = rng.vector(dim * rows_n);
        let d = run_kernel(dot.as_ref(), &query, &rows, dim);
        let l = run_kernel(negl2.as_ref(), &query, &rows, dim);
        for i in 0..rows_n {
            let row = &rows[i * dim..(i + 1) * dim];
            assert_closeCpu(d[i], dot_refCpu(&query, row));
            assert_closeCpu(l[i], negl2_refCpu(&query, row));
        }
    }
}
