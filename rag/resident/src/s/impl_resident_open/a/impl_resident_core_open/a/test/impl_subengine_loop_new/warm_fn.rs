use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::enc::ENC;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::fixture_subengine_struct::FixtureSubengine;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::d::resource_registry::ResourceRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::score_const::SCORE;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_subengine_loop_new::tests::test_handle::TestHandle;
use std::time::Instant;
use crate::e::init_request::InitRequest::Started;

pub(crate) fn warm(fixture: &FixtureSubengine, now: Instant) {
    for key in [ENC, SCORE] {
        match fixture.registrySubengine.request_init(key, 0, now) {
            Started(ticket) => ticket.run(now).unwrap(),
            _ => panic!("expected Started"),
        }
    }
}
