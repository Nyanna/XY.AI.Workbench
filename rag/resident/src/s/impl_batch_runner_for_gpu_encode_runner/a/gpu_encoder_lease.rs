use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::e::init_request::InitRequest::Backoff;
use crate::e::init_request::InitRequest::Loading;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use crate::e::init_request::InitRequest::Unavailable;
use std::mem::drop;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::time::Instant;

pub(crate) fn gpu_encoder_lease(sub: &GpuSubengine, model: &ModelId, task: u64) -> Result<LeaseResource<LoadedEncoder>, String> {
    match sub.request_model(model, task, Instant::now()).map_err(|e| format!("encoder {model}: {e:?}"))? {
        Ready(lease) => Ok(lease),
        Started(ticket) => {
            drop(ticket);
            Err(format!("encoder {model} is not loaded"))
        }
        Loading => Err(format!("encoder {model} is still loading")),
        Backoff { .. } => Err(format!("encoder {model} failed to load")),
        Unavailable => Err(format!("encoder {model} is unavailable")),
    }
}
