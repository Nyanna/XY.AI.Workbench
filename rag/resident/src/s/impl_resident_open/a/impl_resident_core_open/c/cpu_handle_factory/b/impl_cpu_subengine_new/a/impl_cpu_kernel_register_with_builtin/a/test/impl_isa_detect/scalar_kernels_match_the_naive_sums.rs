use crate::a::isa::Isa;
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::dot_with::dot_with::dot_with;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::a::impl_isa_detect::tests::naive_dot::naive_dot;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::a::impl_isa_detect::tests::naive_sq_dist::naive_sq_dist;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::a::impl_isa_detect::tests::ramp_fn::ramp;
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::sq_dist_with::sq_dist_with::sq_dist_with;
use std::convert::From;

#[test]
fn scalar_kernels_match_the_naive_sums() {
    for n in [0usize, 1, 7, 8, 9, 15, 16, 17, 33, 384] {
        let (a, b) = (ramp(n, 0.1), ramp(n, 1.7));
        let tol = 1e-3 * (1.0 + n as f64);
        assert!(
            (f64::from(dot_with(Isa::Scalar, & a, & b)) - naive_dot(& a, & b)).abs() <
            tol
        );
        assert!(
            (f64::from(sq_dist_with(Isa::Scalar, & a, & b)) - naive_sq_dist(& a, & b))
            .abs() < tol
        );
    }
}
