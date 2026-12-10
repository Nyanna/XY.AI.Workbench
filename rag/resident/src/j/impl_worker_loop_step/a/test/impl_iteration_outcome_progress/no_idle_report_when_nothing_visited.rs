#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::test_meta_subengine::TestMetaSubengine;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::allow_flag::allow_flag;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::build_subengine::buildSubengine;
#[cfg(test)]
use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::warm_fn::warm;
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

#[test]
fn loaded_encoder_capacity_is_visible_without_an_entry_to_pull() {
    use crate::a::resource_kind::ResourceKind;
    use crate::e::init_request::InitRequest;
    use crate::h::feed_step::FeedStep;
    use crate::j::impl_worker_loop_step::a::impl_iteration_outcome_progress::tests::enc::ENC;
    use std::sync::Arc;

    let now = Instant::now();
    let idle = buildSubengine(5, false, true, allow_flag());
    let busy = buildSubengine(0, false, true, allow_flag());
    warm(&busy, now);
    assert!(!Arc::new(busy.engine).has_idle_capacity(ResourceKind::Encoder));
    let registry = idle.registrySubengine.clone();
    let mut feed = Arc::new(idle.engine);
    assert!(!feed.has_idle_capacity(ResourceKind::Encoder));
    let InitRequest::Started(ticket) = registry.request_init(ENC, 0, now) else {
        panic!("expected a load ticket");
    };
    ticket.run(now).unwrap();
    assert_eq!(feed.feed(now).claimed, 0);
    assert!(feed.has_idle_capacity(ResourceKind::Encoder));
    assert!(!feed.has_idle_capacity(ResourceKind::Scorer));
}
