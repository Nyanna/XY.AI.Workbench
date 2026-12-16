use crate::c::access_region::AccessRegion;
use crate::a::d_type_d::DTypeD;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem_backend_embedding::MemBackendEmbedding;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::bytes::bytes;
use crate::f::write_embeddings::a::encode_f32_slice::encode_f32_slice;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mem::mem;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use crate::a::normalization::Normalization::None;
use std::clone::Clone;
use std::ops::Index;
use std::sync::atomic::Ordering;

#[test]
fn host_f32_without_normalization_is_copied_bitwise() {
    let (r, b) = mem(64);
    let mut v = vec![1.0f32, 2.0, 3.0, f32::from_bits(0x7FC0_0001), 5.0, 6.0];
    let orig = v.clone();
    let rep = write_embeddings(&r, 8, &mut v, &pnEmbedding(None, 3), DTypeD::F32)
        .unwrap();
    assert_eq!(
        rep, WriteReport { num_vectors : 2, bytes_written : 24, degenerate_count : 0, }
    );
    assert_eq!(v[..3], orig[..3]);
    assert_eq!(v[3].to_bits(), orig[3].to_bits());
    let d = bytes(&b);
    assert_eq!(& d[..8], & [0xAA; 8]);
    assert_eq!(& d[8..32], & encode_f32_slice(& orig, DTypeD::F32).unwrap() [..]);
    assert_eq!(& d[32..], & [0xAA; 32] [..]);
    assert_eq!(b.writes.load(Ordering::SeqCst), 1);
}
