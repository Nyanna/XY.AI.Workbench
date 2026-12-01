use crate::a::query::Query;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_query_batch_from_queries::impl_query_batch_from_queries::tests::q_::q;

#[test]
fn query_single_token() {
    let query = q(1, 1);
    assert_eq!(query.tokens(), 1);
}
