use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::k::fixture_or_skip::a::bytes::a::mem_backend_embedding::MemBackendEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::f::write_embeddings::a::write_report::WriteReport;
#[cfg(test)]
use crate::k::fixture_or_skip::a::bytes::bytes::bytes;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mem::mem;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::sync::atomic::Ordering;

#[test]
fn host_empty_input_succeeds_without_write() {
    let (r, b) = mem(8);
    let rep = write_embeddings(&r, 1000, &mut [], &pnEmbedding(Normalization::L2, 4), DType::F16)
        .unwrap();
    assert_eq!(
        rep, WriteReport { num_vectors : 0, bytes_written : 0, degenerate_count : 0, }
    );
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    assert_eq!(bytes(& b), vec![0xAA; 8]);
}
