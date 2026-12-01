use crate::c::access_region::AccessRegion;
use crate::a::d_type::DType;
#[cfg(test)]
use crate::k::fixture_or_skip::a::bytes::a::mem_backend_embedding::MemBackendEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::a::pooling::Pooling;
use crate::f::write_embeddings::a::write_report::WriteReport;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mem::mem;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::sync::atomic::Ordering;

#[test]
fn host_zero_dim_is_a_pool_norm_error() {
    let (r, b) = mem(16);
    let norm = PoolNorm {
        pooling: Pooling::Mean,
        normalization: Normalization::None,
        dim: 0,
    };
    let e = write_embeddings(&r, 0, &mut [1.0], &norm, DType::F32).unwrap_err();
    assert_eq!(e, OutputError::PoolNorm(PoolNormError::ZeroDimension));
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
}
