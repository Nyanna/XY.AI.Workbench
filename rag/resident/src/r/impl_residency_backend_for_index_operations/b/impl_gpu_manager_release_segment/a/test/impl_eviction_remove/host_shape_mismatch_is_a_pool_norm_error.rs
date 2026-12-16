use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem::mem;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use crate::a::normalization::Normalization::None;
use std::sync::atomic::Ordering;

#[test]
fn host_shape_mismatch_is_a_pool_norm_error() {
    let (r, b) = mem(64);
    let mut v = vec![1.0f32; 5];
    let e = write_embeddings(&r, 0, &mut v, &pnEmbedding(Normalization::L2, 2), DTypeD::F32)
        .unwrap_err();
    assert!(matches!(e, OutputError::PoolNorm(PoolNormError::ShapeMismatch(_))));
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    assert_eq!(v, vec![1.0f32; 5]);
    let e = write_embeddings(&r, 0, &mut v, &pnEmbedding(None, 2), DTypeD::F32)
        .unwrap_err();
    assert!(matches!(e, OutputError::PoolNorm(PoolNormError::ShapeMismatch(_))));
}
