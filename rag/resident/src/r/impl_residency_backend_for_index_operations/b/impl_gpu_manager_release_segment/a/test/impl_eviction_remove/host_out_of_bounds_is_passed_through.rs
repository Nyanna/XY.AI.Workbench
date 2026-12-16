use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::bytes::bytes;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem::mem;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use crate::a::normalization::Normalization::None;

#[test]
fn host_out_of_bounds_is_passed_through() {
    let (r, b) = mem(7);
    let mut v = vec![1.0f32, 2.0];
    let e = write_embeddings(&r, 0, &mut v, &pnEmbedding(None, 2), DTypeD::F32)
        .unwrap_err();
    assert_eq!(
        e, OutputError::Memory(AccessError::OutOfBounds { offset : 0, len : 8, region_len
        : 7, })
    );
    assert_eq!(bytes(& b), vec![0xAA; 7]);
    let e = write_embeddings(
        &r,
        usize::MAX,
        &mut v,
        &pnEmbedding(None, 2),
        DTypeD::F16,
        )
        .unwrap_err();
    assert!(matches!(e, OutputError::Memory(AccessError::OutOfBounds { .. })));
}
