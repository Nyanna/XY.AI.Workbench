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
use std::convert::TryInto;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn host_degenerate_vectors_are_counted_but_succeed() {
    let (r, b) = mem(64);
    let mut v = vec![0.0f32, 0.0, 3.0, 4.0, 1e-20, 0.0, f32::NAN, 1.0];
    let rep = write_embeddings(&r, 0, &mut v, &pnEmbedding(Normalization::L2, 2), DTypeD::F32)
        .unwrap();
    assert_eq!(rep.degenerate_count, 2);
    assert_eq!(rep.num_vectors, 4);
    let d = bytes(&b);
    assert_eq!(& d[..8], & [0u8; 8]);
    let out: Vec<f32> = d[..32]
        .chunks(4)
        .map(|c| f32::from_le_bytes(c.try_into().unwrap()))
        .collect();
    assert!(out[6].is_nan());
    assert_eq!(out[7], 1.0);
}
