use crate::a::metric::Metric;

#[test]
fn metric_kernel_names() {
    assert_eq!(Metric::Dot.kernel_name(), "score_dot");
    assert_eq!(Metric::NegL2Sq.kernel_name(), "score_negl2");
}
