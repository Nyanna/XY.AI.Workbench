use crate::e::init_request::InitRequest;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::d::resource_registry::ResourceRegistry;
use std::time::Instant;
use crate::e::init_request::InitRequest::Started;

pub(crate) fn load(registry: &ResourceRegistry<u32>, key: &str, now: Instant) {
    match registry.request_init(key, 0, now) {
        Started(ticket) => ticket.run(now).unwrap(),
        _ => panic!("expected Started"),
    }
}
