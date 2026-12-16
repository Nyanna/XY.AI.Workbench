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
use std::thread::spawn;
use std::vec::Vec;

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
