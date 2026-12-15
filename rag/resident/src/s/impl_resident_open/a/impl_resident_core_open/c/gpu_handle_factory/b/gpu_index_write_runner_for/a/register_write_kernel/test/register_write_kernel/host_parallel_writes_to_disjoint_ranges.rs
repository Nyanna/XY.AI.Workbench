use crate::c::access_region::AccessRegion;
use crate::a::d_type::DTypeD;
use crate::tests::fixture_or_skip::a::bytes::a::mem_backend_embedding::MemBackendEmbedding;
use crate::a::normalization::Normalization;
use crate::d::output_error::OutputError;
use crate::b::pool_norm::PoolNorm;
use crate::f::write_embeddings::a::write_report::WriteReport;
use crate::tests::fixture_or_skip::a::bytes::bytes::bytes;
use crate::f::write_embeddings::a::encode_f32_slice::encode_f32_slice;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mem::mem;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;
use crate::a::normalization::Normalization::None;
use std::thread::spawn;

#[test]
fn host_parallel_writes_to_disjoint_ranges() {
    let (r, b) = mem(8 * 16);
    let handles: Vec<_> = (0..8usize)
        .map(|t| {
            let r = r.clone();
            spawn(move || {
                let mut v = vec![t as f32 + 1.0; 4];
                write_embeddings(
                    &r,
                    t * 16,
                    &mut v,
                    &pnEmbedding(None, 4),
                    DTypeD::F32,
                    )
                    .unwrap();
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    let d = bytes(&b);
    for t in 0..8usize {
        let want = encode_f32_slice(&[t as f32 + 1.0; 4], DTypeD::F32).unwrap();
        assert_eq!(& d[t * 16..t * 16 + 16], & want[..]);
    }
}
