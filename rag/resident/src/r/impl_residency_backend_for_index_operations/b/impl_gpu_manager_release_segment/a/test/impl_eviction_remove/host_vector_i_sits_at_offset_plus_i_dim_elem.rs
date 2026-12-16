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
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn host_vector_i_sits_at_offset_plus_i_dim_elem() {
    let (r, b) = mem(128);
    let mut v: Vec<f32> = (0..15).map(|i| i as f32 + 1.0).collect();
    let src = v.clone();
    write_embeddings(&r, 10, &mut v, &pnEmbedding(None, 5), DTypeD::F16).unwrap();
    let d = bytes(&b);
    for i in 0..3 {
        let want = encode_f32_slice(&src[i * 5..i * 5 + 5], DTypeD::F16).unwrap();
        let at = 10 + i * 5 * 2;
        assert_eq!(& d[at..at + 10], & want[..]);
    }
}
