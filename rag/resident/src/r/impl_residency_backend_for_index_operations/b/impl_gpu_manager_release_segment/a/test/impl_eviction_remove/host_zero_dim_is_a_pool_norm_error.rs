use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem::mem;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use crate::a::normalization::Normalization::None;
use crate::a::pooling::Pooling::Mean;
use std::sync::atomic::Ordering;

#[test]
fn host_zero_dim_is_a_pool_norm_error() {
    let (r, b) = mem(16);
    let norm = PoolNorm {
        pooling: Mean,
        normalization: None,
        dim: 0,
    };
    let e = write_embeddings(&r, 0, &mut [1.0], &norm, DTypeD::F32).unwrap_err();
    assert_eq!(e, OutputError::PoolNorm(PoolNormError::ZeroDimension));
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
}
