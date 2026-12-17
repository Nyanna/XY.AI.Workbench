use crate::a::batch::Batch;
use crate::a::lib_tensor::LibTensor;
use crate::a::model_id::ModelId;
use crate::d::lease_resource::LeaseResource;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::e::init_request::InitRequest::{Backoff, Loading, Ready, Started, Unavailable};
use crate::p::gpu_subengine::GpuSubengine;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::pool_on_device::pool_on_device;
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

pub(crate) fn gpu_encode_group(loaded: &LoadedEncoder, group: &Batch) -> Result<LibTensor, String> {
    let encoder = &loaded.encoder;
    if encoder.projection.is_some() {
        return Err("projection layers do not run on the GPU".into());
    }
    let hidden = encoder.model.forward_hidden(&group.input_ids, &group.attention_mask, group.rows, group.seq_len)
        .map_err(|e| format!("encoder forward pass: {e:?}"))?;
    pool_on_device(&hidden, &group.attention_mask, &encoder.pool_norm)
}
