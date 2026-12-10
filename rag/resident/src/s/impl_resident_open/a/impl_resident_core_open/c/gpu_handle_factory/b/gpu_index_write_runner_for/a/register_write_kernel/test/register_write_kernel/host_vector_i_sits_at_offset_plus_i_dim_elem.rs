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
use crate::f::write_embeddings::a::encode_f32_slice::encode_f32_slice;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mem::mem;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn host_vector_i_sits_at_offset_plus_i_dim_elem() {
    let (r, b) = mem(128);
    let mut v: Vec<f32> = (0..15).map(|i| i as f32 + 1.0).collect();
    let src = v.clone();
    write_embeddings(&r, 10, &mut v, &pnEmbedding(Normalization::None, 5), DType::F16).unwrap();
    let d = bytes(&b);
    for i in 0..3 {
        let want = encode_f32_slice(&src[i * 5..i * 5 + 5], DType::F16).unwrap();
        let at = 10 + i * 5 * 2;
        assert_eq!(& d[at..at + 10], & want[..]);
    }
}
