use crate::a::isa::Isa;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::b::impl_cpu_subengine_new::a::impl_cpu_kernel_register_with_builtin::impl_cpu_kernel_register_with_builtin::tests::lcg_cpu::LcgCpu;
use crate::a::metric::Metric;
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::row_score::row_score;
use crate::a::isa::Isa::Scalar;
use crate::a::metric::Metric::Dot;
use crate::a::metric::Metric::NegL2Sq;

#[test]
fn simd_and_scalar_paths_agree() {
    let detected = Isa::detect();
    let mut rng = LcgCpu(11);
    for dim in [3usize, 8, 17, 64, 384] {
        let query = rng.vector(dim);
        let row = rng.vector(dim);
        for metric in [Dot, NegL2Sq] {
            let simd = row_score(detected, metric, &query, &row);
            let scalar = row_score(Scalar, metric, &query, &row);
            assert!(
                (simd - scalar).abs() <= 1e-4 * (1.0 + scalar.abs()),
                "{metric:?} dim {dim}"
            );
        }
    }
}
