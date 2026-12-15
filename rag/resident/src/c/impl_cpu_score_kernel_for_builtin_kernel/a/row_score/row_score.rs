use crate::a::isa::Isa;
use crate::a::metric::Metric;
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::dot_with::dot_with::dot_with;
use crate::c::impl_cpu_score_kernel_for_builtin_kernel::a::row_score::b::sq_dist_with::sq_dist_with::sq_dist_with;
use crate::a::metric::Metric::Dot;
use crate::a::metric::Metric::NegL2Sq;

pub(crate) fn row_score(isa: Isa, metric: Metric, query: &[f32], row: &[f32]) -> f32 {
    match metric {
        Dot => dot_with(isa, query, row),
        NegL2Sq => -sq_dist_with(isa, query, row),
    }
}
