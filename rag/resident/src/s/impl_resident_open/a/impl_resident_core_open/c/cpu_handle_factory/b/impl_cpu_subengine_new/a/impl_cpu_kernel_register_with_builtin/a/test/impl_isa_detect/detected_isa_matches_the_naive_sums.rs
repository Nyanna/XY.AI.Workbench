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
fn detected_isa_matches_the_naive_sums() {
    let isa = Isa::detect();
    for n in [0usize, 1, 3, 4, 7, 8, 9, 15, 16, 17, 31, 32, 33, 384] {
        let (a, b) = (ramp(n, 0.3), ramp(n, 2.9));
        let tol = 1e-3 * (1.0 + n as f64);
        assert!(
            (f64::from(dot_with(isa, & a, & b)) - naive_dot(& a, & b)).abs() < tol,
            "dot n={n}"
        );
        assert!(
            (f64::from(sq_dist_with(isa, & a, & b)) - naive_sq_dist(& a, & b)).abs() <
            tol, "sq_dist n={n}"
        );
    }
}
