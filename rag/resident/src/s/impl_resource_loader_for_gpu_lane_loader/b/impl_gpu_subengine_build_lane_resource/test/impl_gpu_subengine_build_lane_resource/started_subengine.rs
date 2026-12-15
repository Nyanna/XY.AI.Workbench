use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use std::time::Instant;
use crate::e::init_request::InitRequest::Backoff;
use crate::e::init_request::InitRequest::Loading;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use crate::e::init_request::InitRequest::Unavailable;

pub(crate) fn startedSubengine(sub: &GpuSubengine, id: &ModelId, now: Instant) -> LoadTicket<LoadedEncoder> {
    match sub.request_model(id, 1, now).unwrap() {
        Started(ticket) => ticket,
        Ready(_) => panic!("already ready"),
        Loading => panic!("already loading"),
        Backoff { .. } => panic!("in backoff"),
        Unavailable => panic!("unavailable"),
    }
}
