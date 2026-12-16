use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::bytes::bytes;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem::mem;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::sync::atomic::Ordering;

#[test]
fn host_empty_input_succeeds_without_write() {
    let (r, b) = mem(8);
    let rep = write_embeddings(&r, 1000, &mut [], &pnEmbedding(Normalization::L2, 4), DTypeD::F16)
        .unwrap();
    assert_eq!(
        rep, WriteReport { num_vectors : 0, bytes_written : 0, degenerate_count : 0, }
    );
    assert_eq!(b.writes.load(Ordering::SeqCst), 0);
    assert_eq!(bytes(& b), vec![0xAA; 8]);
}
