use crate::e::batch_spec::BatchSpec;
use crate::i::impl_fused_max_sim_new::tests::exec::Exec;
use crate::i::impl_fused_max_sim_new::tests::fixture_max::FixtureMax;
use crate::h::fused_max_sim::FusedMaxSim;
use crate::a::hit_topk::HitTopk;
use crate::a::launch_outcome::LaunchOutcome;
use crate::c::max_sim_error::MaxSimError;
use crate::g::max_sim_op::MaxSimOp;
use crate::i::impl_fused_max_sim_new::tests::mock_io::MockIo;
use crate::b::region_handle::RegionHandle;
use crate::d::segment_desc::SegmentDesc;
use crate::f::top_k_request::TopKRequest;
use crate::i::impl_fused_max_sim_new::tests::assert_hits::assert_hits;
use crate::i::impl_fused_max_sim_new::tests::fixture_max_fn::fixtureMax;
use crate::i::impl_fused_max_sim_new::tests::flat::flat;
use crate::i::impl_fused_max_sim_new::tests::fused::fused;
use crate::i::impl_fused_max_sim_new::tests::queries::queries;
use std::ops::Deref;
use std::ops::Index;
use std::option::Option::None;
use std::result::Result::Ok;
use std::vec::Vec;

#[test]
fn fused_variable_scores_whole_segment() {
    let f = fixtureMax(&[3, 0, 5, 2]);
    let (q0, q1, _) = queries();
    let qs: Vec<&[f32]> = vec![& q0, & q1];
    let io = MockIo::new(flat(&f.score_matrix(0..4, &qs)));
    let (op, specs) = fused(Ok(LaunchOutcome::Hits { hits: 0 }), &io, None);
    let got = op.top_k(&f.req(f.variable(), 1..4, &qs, 5)).unwrap();
    assert_hits(&got, &f.expected(1..4, &qs, 5));
    assert_eq!(specs.lock().unwrap() [0].segments[0], f.variable());
    assert_eq!(* io.alloc_bytes.lock().unwrap(), vec![2 * 4 * 4]);
}
