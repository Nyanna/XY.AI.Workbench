#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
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
use std::time::Instant;

#[test]
fn exhausted_capacity_marks_busy_and_ends_early() {
    let f = buildSubengine(1, false, true, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    let a = f.own.push(metaSubengine(ResourceKind::Encoder), 1);
    let b = f.own.push(metaSubengine(ResourceKind::Encoder), 2);
    let c = f.shared.push(metaSubengine(ResourceKind::Encoder), 3);
    let out = f.engine.run_iteration(now);
    assert_eq!(out.claimed, 1);
    assert!(out.idle.is_empty());
    assert_eq!(a.state(), StateQueue::Succeeded);
    assert_eq!(b.state(), StateQueue::Pending);
    assert_eq!(c.state(), StateQueue::Pending);
    assert_eq!(f.shared.len(), 1);
}
