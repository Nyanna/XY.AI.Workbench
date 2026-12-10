#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::f::idle_notice::IdleNotice;
use crate::g::iteration_outcome::IterationOutcome;
use crate::d::load_ticket::LoadTicket;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::allow_flag::allow_flag;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::build_subengine::buildSubengine;
use std::time::Instant;

#[test]
fn no_lazy_init_without_matching_entry() {
    let f = buildSubengine(100, false, false, allow_flag());
    let out = f.engine.run_iteration(Instant::now());
    assert_eq!(out.inits_started, 0);
    assert!(f.tickets.lock().is_empty());
    assert!(out.idle.is_empty());
}
