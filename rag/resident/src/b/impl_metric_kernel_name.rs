use crate::a::metric::Metric::Dot;
use crate::a::metric::Metric::NegL2Sq;
use crate::a::kernel_score_dot::KERNEL_SCORE_DOT;
use crate::a::kernel_score_negl2::KERNEL_SCORE_NEGL2;
use crate::a::metric::Metric;

impl Metric {
    pub(crate) fn kernel_name(self) -> &'static str {
        match self {
            Dot => KERNEL_SCORE_DOT,
            NegL2Sq => KERNEL_SCORE_NEGL2,
        }
    }
}

#[cfg(test)]
#[path = "test/impl_metric_kernel_name.rs"]
mod tests;
