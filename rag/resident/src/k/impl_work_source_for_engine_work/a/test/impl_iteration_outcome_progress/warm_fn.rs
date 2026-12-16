use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::enc::ENC;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::fixture_subengine_struct::FixtureSubengine;
use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::d::resource_registry::ResourceRegistry;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::score_const::SCORE;
use crate::k::impl_work_source_for_engine_work::a::impl_iteration_outcome_progress::tests::test_handle::TestHandle;
use std::time::Instant;

pub(crate) fn warm(fixture: &FixtureSubengine, now: Instant) {
    for key in [ENC, SCORE] {
        match fixture.registrySubengine.request_init(key, 0, now) {
            InitRequest::Started(ticket) => ticket.run(now).unwrap(),
            _ => panic!("expected Started"),
        }
    }
}
