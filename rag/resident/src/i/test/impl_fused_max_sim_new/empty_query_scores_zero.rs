use crate::i::impl_fused_max_sim_new::tests::cpu_ops::CpuOps;
use crate::i::impl_fused_max_sim_new::tests::fixture_max::FixtureMax;
use crate::a::hit_topk::HitTopk;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
use crate::d::segment_desc::SegmentDesc;
use crate::c::tiled_max_sim::TiledMaxSim;
use crate::f::top_k_request::TopKRequest;
use crate::i::impl_fused_max_sim_new::tests::fixture_max_fn::fixtureMax;
use crate::i::impl_fused_max_sim_new::tests::tiled::tiled;
use std::default::Default;
use std::iter::Iterator;
use std::ops::Index;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn empty_query_scores_zero() {
    let f = fixtureMax(&[0, 2]);
    let empty: Vec<f32> = Vec::new();
    let qs: Vec<&[f32]> = vec![& empty];
    let op = tiled(&Arc::new(CpuOps::default()), 4);
    let got = op.top_k(&f.req(f.variable(), 0..2, &qs, 5)).unwrap();
    assert!(got[0].iter().all(| h | h.score == 0.0));
    assert_eq!(got[0].len(), 2);
}
