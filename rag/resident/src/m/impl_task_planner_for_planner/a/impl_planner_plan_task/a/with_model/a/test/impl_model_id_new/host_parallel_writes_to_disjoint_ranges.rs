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
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mem::mem;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::pn_embedding::pnEmbedding;
use crate::f::write_embeddings::write_embeddings::write_embeddings;
use std::clone::Clone;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn host_parallel_writes_to_disjoint_ranges() {
    let (r, b) = mem(8 * 16);
    let handles: Vec<_> = (0..8usize)
        .map(|t| {
            let r = r.clone();
            std::thread::spawn(move || {
                let mut v = vec![t as f32 + 1.0; 4];
                write_embeddings(
                    &r,
                    t * 16,
                    &mut v,
                    &pnEmbedding(Normalization::None, 4),
                    DType::F32,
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
        let want = encode_f32_slice(&[t as f32 + 1.0; 4], DType::F32).unwrap();
        assert_eq!(& d[t * 16..t * 16 + 16], & want[..]);
    }
}
