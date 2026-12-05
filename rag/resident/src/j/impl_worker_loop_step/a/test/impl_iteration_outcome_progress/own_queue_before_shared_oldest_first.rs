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
