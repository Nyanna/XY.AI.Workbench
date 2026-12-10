#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::enc::ENC;
use crate::h::feed_step::FeedStep;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::e::init_request::InitRequest;
use crate::g::iteration_outcome::IterationOutcome;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::g::subengine_loop::SubengineLoop;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_meta_subengine::TestMetaSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::allow_flag::allow_flag;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::build_subengine::buildSubengine;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::warm_fn::warm;
use std::clone::Clone;
use std::sync::Arc;
use std::time::Instant;

#[test]
fn loaded_encoder_capacity_is_visible_without_an_entry_to_pull() {
    
    
    
    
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
