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
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mem::mem;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::convert::TryInto;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn host_degenerate_vectors_are_counted_but_succeed() {
    let (r, b) = mem(64);
    let mut v = vec![0.0f32, 0.0, 3.0, 4.0, 1e-20, 0.0, f32::NAN, 1.0];
    let rep = write_embeddings(&r, 0, &mut v, &pnEmbedding(Normalization::L2, 2), DType::F32)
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
