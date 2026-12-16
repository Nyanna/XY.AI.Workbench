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
use crate::b::source_error_query::SourceErrorQuery;
use crate::f::top_k_request::TopKRequest;
use crate::i::impl_fused_max_sim_new::tests::fixture_max_fn::fixtureMax;
use crate::i::impl_fused_max_sim_new::tests::fused::fused;
use crate::i::impl_fused_max_sim_new::tests::queries::queries;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn fused_validates_and_short_circuits_before_io() {
    let f = fixtureMax(&[3, 3]);
    let (q0, _, _) = queries();
    let qs: Vec<&[f32]> = vec![& q0];
    let io = MockIo::new(vec![]);
    let (op, specs) = fused(Ok(LaunchOutcome::Hits { hits: 0 }), &io, None);
    assert!(
        matches!(op.top_k(& f.req(f.fixed(48), 0..9, & qs, 2)),
        Err(MaxSimError::Source(_)))
    );
    assert!(
        matches!(op.top_k(& f.req(f.fixed(50), 0..2, & qs, 2)), Err(MaxSimError::Shape {
        what : "stride", .. }))
    );
    let none: Vec<&[f32]> = Vec::new();
    assert!(op.top_k(& f.req(f.fixed(48), 0..2, & none, 2)).unwrap().is_empty());
    assert_eq!(
        op.top_k(& f.req(f.fixed(48), 0..2, & qs, 0)).unwrap(), vec![Vec::<HitTopk
        >::new()]
    );
    assert_eq!(io.uploads.load(Ordering::SeqCst), 0);
    assert!(specs.lock().unwrap().is_empty());
}
