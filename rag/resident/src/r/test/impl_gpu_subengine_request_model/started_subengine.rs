use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::init_request::InitRequest;
use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use std::time::Instant;

pub(crate) fn startedSubengine(sub: &GpuSubengine, id: &ModelId, now: Instant) -> LoadTicket<LoadedEncoder> {
    match sub.request_model(id, 1, now).unwrap() {
        InitRequest::Started(ticket) => ticket,
        InitRequest::Ready(_) => panic!("already ready"),
        InitRequest::Loading => panic!("already loading"),
        InitRequest::Backoff { .. } => panic!("in backoff"),
        InitRequest::Unavailable => panic!("unavailable"),
    }
}
