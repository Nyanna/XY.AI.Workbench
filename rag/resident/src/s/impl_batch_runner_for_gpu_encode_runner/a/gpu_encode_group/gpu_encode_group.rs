use crate::a::batch::Batch;
use crate::c::encoder::Encoder;
use crate::a::lib_tensor::LibTensor;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::b::pool_norm::PoolNorm;
use crate::a::projection::Projection;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::gpu_encode_group::a::pool_on_device::pool_on_device;
use std::convert::Into;
use std::result::Result::Err;
use std::result::Result;
use std::string::String;

pub(crate) fn gpu_encode_group(loaded: &LoadedEncoder, group: &Batch) -> Result<LibTensor, String> {
    let encoder = &loaded.encoder;
    if encoder.projection.is_some() {
        return Err("projection layers do not run on the GPU".into());
    }
    let hidden = encoder.model.forward_hidden(&group.input_ids, &group.attention_mask, group.rows, group.seq_len)
        .map_err(|e| format!("encoder forward pass: {e:?}"))?;
    pool_on_device(&hidden, &group.attention_mask, &encoder.pool_norm)
}
