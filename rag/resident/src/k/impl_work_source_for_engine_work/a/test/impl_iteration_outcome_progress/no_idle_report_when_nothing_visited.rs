use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::g::subengine_loop::SubengineLoop;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_handle::TestHandle;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::allow_flag::allow_flag;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::build_subengine::buildSubengine;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::warm_fn::warm;
use std::time::Instant;

#[test]
fn no_idle_report_when_nothing_visited() {
    let f = buildSubengine(5, false, true, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    let out = f.engine.run_iteration(now);
    assert!(out.idle.is_empty());
    assert_eq!(out.claimed, 0);
}
