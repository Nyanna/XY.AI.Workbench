use crate::a::model_id::ModelId;
use crate::e::init_request::InitRequest;
use crate::p::gpu_subengine::GpuSubengine;
use std::result::Result::Err;
use std::result::Result::Ok;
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
        InitRequest::Ready(lease) => lease.release(Instant::now()),
        InitRequest::Started(ticket) => sub
            .load_model(model, ticket, Instant::now())
            .map_err(|e| format!("encoder {model}: {e:?}"))?,
        InitRequest::Loading => return Err(format!("encoder {model} is loading elsewhere")),
        InitRequest::Backoff { .. } => {
            return Err(format!("encoder {model} failed to load recently"));
        }
        InitRequest::Unavailable => return Err(format!("encoder {model} is unavailable")),
    }
    let InitRequest::Ready(lease) = request(sub)? else {
        return Err(format!("encoder {model} is not ready after loading"));
    };
    let pad = lease.handle.encoder.model.config.pad_token_id;
    lease.release(Instant::now());
    u32::try_from(pad).map_err(|_| format!("encoder {model}: pad token {pad} is out of range"))
}
