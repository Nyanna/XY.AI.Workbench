#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::enc::ENC;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::a::pull_filter::PullFilter;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::build_subengine::buildSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::meta_subengine_fn::metaSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::requirements_fn::requirements;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::warm_fn::warm;
use std::clone::Clone;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Instant;

#[test]
fn idle_reported_for_free_slot_without_hit() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let filter: PullFilter<TestMetaSubengine> = Arc::new(move |_| {
        counter.fetch_add(1, Ordering::SeqCst) == 0
    });
    let mut f = buildSubengine(5, false, true, filter);
    f.filter_calls = calls;
    let now = Instant::now();
    warm(&f, now);
    let entry = f.own.push(metaSubengine(ResourceKind::Encoder), 1);
    let out = f.engine.run_iteration(now);
    assert_eq!(out.claimed, 0);
    assert!(! out.progress());
    assert_eq!(entry.state(), StateQueue::Pending);
    assert_eq!(
        out.idle, vec![IdleNotice { key : ENC.to_string(), kind : ResourceKind::Encoder,
        requirements : requirements(ResourceKind::Encoder), }]
    );
    assert!(f.filter_calls.load(Ordering::SeqCst) >= 2);
}
