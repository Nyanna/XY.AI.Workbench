use crate::i::impl_fused_max_sim_new::tests::cpu_ops::CpuOps;
use crate::i::impl_fused_max_sim_new::tests::fixture_max::FixtureMax;
use crate::a::hit_topk::HitTopk;
use crate::i::impl_fused_max_sim_new::tests::hole_source_max::HoleSourceMax;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
use crate::b::ram_source::RamSource;
use crate::d::segment_desc::SegmentDesc;
use crate::c::tiled_max_sim::TiledMaxSim;
use crate::f::top_k_request::TopKRequest;
use crate::i::impl_fused_max_sim_new::tests::fixture_max_fn::fixtureMax;
use crate::i::impl_fused_max_sim_new::tests::queries::queries;
use crate::i::impl_fused_max_sim_new::tests::tiled::tiled;
use std::clone::Clone;
use std::default::Default;
use std::iter::Iterator;
use std::ops::Index;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn missing_slot_offset_is_skipped() {
    let f = fixtureMax(&[2, 2, 2]);
    let hole = HoleSourceMax(f.src.clone());
    let (q0, _, _) = queries();
    let qs: Vec<&[f32]> = vec![& q0];
    let op = tiled(&Arc::new(CpuOps::default()), 2);
    let mut r = f.req(f.variable(), 0..3, &qs, 5);
    r.src = &hole;
    let got = op.top_k(&r).unwrap();
    let offsets: Vec<u64> = got[0].iter().map(|h| h.offset).collect();
    assert_eq!(offsets.len(), 2);
    assert!(! offsets.contains(& f.offsets[1]));
}
