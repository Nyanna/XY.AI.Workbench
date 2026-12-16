use std::thread::scope;
use crate::i::impl_fused_max_sim_new::tests::cpu_ops::CpuOps;
use crate::i::impl_fused_max_sim_new::tests::fixture_max::FixtureMax;
use crate::a::hit_topk::HitTopk;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
use crate::d::segment_desc::SegmentDesc;
use crate::c::tiled_max_sim::TiledMaxSim;
use crate::f::top_k_request::TopKRequest;
use crate::i::impl_fused_max_sim_new::tests::assert_hits::assert_hits;
use crate::i::impl_fused_max_sim_new::tests::fixture_max_fn::fixtureMax;
use crate::i::impl_fused_max_sim_new::tests::queries::queries;
use crate::i::impl_fused_max_sim_new::tests::tiled::tiled;
use std::default::Default;
use std::sync::Arc;
use std::vec::Vec;

#[test]
fn concurrent_calls_agreeMax() {
    let f = fixtureMax(&[3, 4, 5]);
    let (q0, q1, _) = queries();
    let qs: Vec<&[f32]> = vec![& q0, & q1];
    let op = tiled(&Arc::new(CpuOps::default()), 2);
    let want = f.expected(0..3, &qs, 3);
    scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let got = op.top_k(&f.req(f.variable(), 0..3, &qs, 3)).unwrap();
                assert_hits(&got, &want);
            });
        }
    });
}
