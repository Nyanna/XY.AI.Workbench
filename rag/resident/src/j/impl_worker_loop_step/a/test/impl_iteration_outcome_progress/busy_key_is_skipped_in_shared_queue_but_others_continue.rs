#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::fixture_subengine_struct::FixtureSubengine;
use crate::g::iteration_outcome::IterationOutcome;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::allow_flag::allow_flag;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::build_subengine::buildSubengine;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::meta_subengine_fn::metaSubengine;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::warm_fn::warm;
use std::clone::Clone;
use std::time::Instant;
#[test]
fn busy_key_is_skipped_in_shared_queue_but_others_continue() {
    let f = buildSubengine(1, false, false, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    f.own.push(metaSubengine(ResourceKind::Encoder), 1);
    f.own.push(metaSubengine(ResourceKind::Encoder), 2);
    f.shared.push(metaSubengine(ResourceKind::Encoder), 3);
    f.shared.push(metaSubengine(ResourceKind::Scorer), 4);
    assert_eq!(f.engine.run_iteration(now).claimed, 1);
    assert_eq!(f.engine.run_iteration(now).claimed, 1);
    assert_eq!(f.engine.run_iteration(now).claimed, 0);
    let mut log = f.log.lock().clone();
    log.sort();
    assert_eq!(log, vec![1, 4]);
}
