use crate::a::device_kind::DeviceKind;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::b::pool_norm::PoolNorm;
use crate::b::transformer_model::TransformerModel;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use std::iter::Iterator;
use std::vec::Vec;

/// Pooled, normalized e5 vectors of the batch computed on the CPU reference path.
pub(crate) fn cpu_pooled(ids: &[u32], mask: &[u32], rows: usize, seq_len: usize) -> Vec<f32> {
    let descriptor = e5_descriptor();
    let model = TransformerModel::load(&descriptor, DeviceKind::Cpu).unwrap();
    let hidden = model.encode(ids, mask, rows, seq_len).unwrap();
    let mask: Vec<u8> = mask.iter().map(|&m| u8::from(m != 0)).collect();
    let norm = PoolNorm { pooling: Pooling::Mean, normalization: Normalization::L2, dim: descriptor.dimension };
    norm.apply(&hidden, &mask, rows, seq_len).unwrap().vectors
}
