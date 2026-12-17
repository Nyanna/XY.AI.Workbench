use crate::c::encoder::Encoder;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_subengine::GpuSubengine;
use crate::d::lease_resource::LeaseResource;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::b::transformer_model::TransformerModel;
use crate::e::init_request::InitRequest::Backoff;
use crate::e::init_request::InitRequest::Loading;
use crate::e::init_request::InitRequest::Ready;
use crate::e::init_request::InitRequest::Started;
use crate::e::init_request::InitRequest::Unavailable;
use std::convert::TryFrom;
use std::ops::Fn;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;
use std::time::Instant;

/// Loads the encoder registered as `model` on `sub` on the caller's thread unless it is loaded,
/// and returns the pad token of its model configuration.
pub(crate) fn load_gpu_encoder(sub: &GpuSubengine, model: &ModelId) -> Result<u32, String> {
    let request = |sub: &GpuSubengine| {
        sub.request_model(model, 0, Instant::now())
            .map_err(|e| format!("encoder {model}: {e:?}"))
    };
    match request(sub)? {
        Ready(lease) => lease.release(Instant::now()),
        Started(ticket) => {
            sub.load_model(model, ticket, Instant::now())
                .map_err(|e| format!("encoder {model}: {e:?}"))?
        }
        Loading => {
            return Err(format!("encoder {model} is loading elsewhere"));
        }
        Backoff { .. } => {
            return Err(format!("encoder {model} failed to load recently"));
        }
        Unavailable => return Err(format!("encoder {model} is unavailable")),
    }
    let Ready(lease) = request(sub)? else {
        return Err(format!("encoder {model} is not ready after loading"));
    };
    let pad = lease.handle.encoder.model.config.pad_token_id;
    lease.release(Instant::now());
    u32::try_from(pad)
        .map_err(|_| format!("encoder {model}: pad token {pad} is out of range"))
}

#[cfg(test)]
#[path = "test/load_gpu_encoder.rs"]
mod tests;
