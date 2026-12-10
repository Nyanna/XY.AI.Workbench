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
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn host_l2_normalizes_in_place_and_writes_dense_vectors() {
    for dtype in [DType::F32, DType::F16, DType::BF16] {
        let es = dtype.size_in_bytes();
        let (r, b) = mem(64);
        let mut v = vec![3.0f32, 4.0, 0.0, 1.0, 0.0, 2.0];
        let rep = write_embeddings(&r, 4, &mut v, &pnEmbedding(Normalization::L2, 2), dtype)
            .unwrap();
        assert_eq!(rep.num_vectors, 3);
        assert_eq!(rep.bytes_written, 6 * es);
        assert_eq!(rep.degenerate_count, 0);
        assert!((v[0] - 0.6).abs() < 1e-6 && (v[1] - 0.8).abs() < 1e-6);
        assert_eq!(& v[2..], & [0.0, 1.0, 0.0, 1.0]);
        let d = bytes(&b);
        assert_eq!(& d[..4], & [0xAA; 4]);
        assert_eq!(& d[4..4 + 6 * es], & encode_f32_slice(& v, dtype).unwrap() [..]);
        assert!(d[4 + 6 * es..].iter().all(| x | * x == 0xAA));
    }
}
