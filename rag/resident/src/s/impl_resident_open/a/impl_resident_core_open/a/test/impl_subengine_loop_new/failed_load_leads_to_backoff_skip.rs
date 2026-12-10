#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::g::iteration_outcome::IterationOutcome;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::d::queue::Queue;
use crate::a::resource_kind::ResourceKind;
use crate::d::impl_ticket_wait::a::state_queue::StateQueue;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
use crate::c::ticket::Ticket;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::allow_flag::allow_flag;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::build_subengine::buildSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::meta_subengine_fn::metaSubengine;
use std::time::Instant;

#[test]
fn failed_load_leads_to_backoff_skip() {
    let f = buildSubengine(100, true, false, allow_flag());
    let now = Instant::now();
    let ticket = f.own.push(metaSubengine(ResourceKind::Encoder), 1);
    assert_eq!(f.engine.run_iteration(now).inits_started, 1);
    let started = f.tickets.lock().pop().unwrap();
    assert!(started.run(now).is_err());
    let out = f.engine.run_iteration(now);
    assert_eq!(out.inits_started, 0);
    assert_eq!(out.claimed, 0);
    assert_eq!(ticket.state(), StateQueue::Pending);
}
