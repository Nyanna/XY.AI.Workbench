use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::enc::ENC;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::score_const::SCORE;
use crate::g::subengine_loop::SubengineLoop;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_handle::TestHandle;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::allow_flag::allow_flag;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::build_subengine::buildSubengine;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::warm_fn::warm;
use std::ops::Add;
use std::string::ToString;
use std::time::Duration;
use std::time::Instant;

#[test]
fn eviction_runs_once_at_end_without_probing() {
    let f = buildSubengine(5, false, true, allow_flag());
    let t0 = Instant::now();
    warm(&f, t0);
    let out = f.engine.run_iteration(t0 + Duration::from_secs(1));
    assert!(out.evicted.is_empty());
    let out = f.engine.run_iteration(t0 + Duration::from_secs(1000));
    assert_eq!(out.evicted, vec![ENC.to_string(), SCORE.to_string()]);
    assert!(out.idle.is_empty());
}
