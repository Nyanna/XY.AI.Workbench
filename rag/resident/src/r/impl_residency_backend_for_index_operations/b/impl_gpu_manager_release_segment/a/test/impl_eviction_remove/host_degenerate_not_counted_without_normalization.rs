use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem::mem;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use crate::a::normalization::Normalization::None;

#[test]
fn host_degenerate_not_counted_without_normalization() {
    let (r, _b) = mem(16);
    let mut v = vec![0.0f32; 4];
    let rep = write_embeddings(&r, 0, &mut v, &pnEmbedding(None, 2), DTypeD::F32)
        .unwrap();
    assert_eq!(rep.degenerate_count, 0);
}
