#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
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
use std::ops::Deref;
use std::time::Instant;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
#[test]
fn own_queue_before_shared_oldest_first() {
    let f = buildSubengine(100, false, false, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    f.shared.push(metaSubengine(ResourceKind::Encoder), 3);
    f.own.push(metaSubengine(ResourceKind::Encoder), 1);
    f.own.push(metaSubengine(ResourceKind::Encoder), 2);
    for _ in 0..3 {
        let out = f.engine.run_iteration(now);
        assert_eq!(out.claimed, 1);
        assert!(out.progress());
        assert!(out.idle.is_empty());
    }
    assert_eq!(* f.log.lock(), vec![1, 2, 3]);
}
#[test]
fn dual_cpu_feed_services_shared_even_with_an_own_backlog() {
    let f = buildSubengine(100, false, false, allow_flag());
    let now = Instant::now();
    warm(&f, now);
    let shared = f.shared.push(metaSubengine(ResourceKind::Encoder), 3);
    let first = f.own.push(metaSubengine(ResourceKind::Scorer), 1);
    let second = f.own.push(metaSubengine(ResourceKind::Scorer), 2);
    assert_eq!(f.engine.run_dual_cpu_iteration(now).claimed, 2);
    assert_eq!(shared.state(), StateQueue::Succeeded);
    assert_eq!(first.state(), StateQueue::Succeeded);
    assert_eq!(second.state(), StateQueue::Pending);
    assert_eq!(f.engine.run_dual_cpu_iteration(now).claimed, 1);
    assert_eq!(second.state(), StateQueue::Succeeded);
    assert_eq!(* f.log.lock(), [3, 1, 2]);
}
