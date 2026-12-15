use crate::a::device_kind::DeviceKind;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pool_norm_error::PoolNormError;
use crate::r::impl_batch_runner_for_encode_runner::b::impl_cpu_context_encode::c::impl_encoder_encode_async::a::pool_norm_output::PoolNormOutput;
use crate::a::pooling::Pooling;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use std::convert::From;
use std::iter::Iterator;
use std::vec::Vec;
use crate::a::device_kind::DeviceKind::CpuKind;
use crate::a::pooling::Pooling::Mean;

/// Pooled, normalized e5 vectors of the batch computed on the CPU reference path.
pub(crate) fn cpu_pooled(ids: &[u32], mask: &[u32], rows: usize, seq_len: usize) -> Vec<f32> {
    let descriptor = e5_descriptor();
    let model = TransformerModel::load(&descriptor, CpuKind).unwrap();
    let hidden = model.encode(ids, mask, rows, seq_len).unwrap();
    let mask: Vec<u8> = mask.iter().map(|&m| u8::from(m != 0)).collect();
    let norm = PoolNorm { pooling: Mean, normalization: Normalization::L2, dim: descriptor.dimension };
    norm.apply(&hidden, &mask, rows, seq_len).unwrap().vectors
}
