use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::d::queue::Queue;
use crate::g::subengine_loop::SubengineLoop;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_handle::TestHandle;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
use crate::c::ticket::Ticket;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::allow_flag::allow_flag;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::build_subengine::buildSubengine;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::meta_subengine_fn::metaSubengine;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::warm_fn::warm;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Scorer;
use std::ops::Deref;
use std::time::Instant;

#[test]
fn iteration_ends_after_one_batch() {
    let f = buildSubengine(100, false, false, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    f.own.push(metaSubengine(Encoder), 1);
    f.own.push(metaSubengine(Scorer), 2);
    f.shared.push(metaSubengine(Encoder), 3);
    let out = f.engine.run_iteration(now);
    assert_eq!(out.claimed, 1);
    assert!(out.idle.is_empty());
    assert_eq!(* f.log.lock(), vec![1]);
    assert!(! f.own.is_empty());
    assert!(! f.shared.is_empty());
}
