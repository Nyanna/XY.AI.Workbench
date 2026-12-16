use crate::b::compute_d_types::ComputeDTypes;
use crate::a::d_type_d::DTypeD;
use crate::a::lib_tensor::LibTensor;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::cosine::cosine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::cpu_pooled::cpu_pooled;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::padded_batch::padded_batch;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::pool_on_device::pool_on_device;
use crate::a::device_kind::DeviceKind::Gpu;
use crate::a::pooling::Pooling::Mean;
use std::iter::Iterator;
use std::vec::Vec;

/// A half precision encoder rounds every activation to an 11 bit mantissa (relative error up
/// to 2^-11 per operation over 12 layers); the pooled direction must still agree.
#[test]
fn f16_gpu_vectors_stay_close_to_the_cpu_reference() {
    let mut descriptor = e5_descriptor();
    descriptor.compute_dtypes.gpu = DTypeD::F16;
    let dim = descriptor.dimension;
    let model = TransformerModel::load(&descriptor, Gpu)
        .unwrap_or_else(|e| panic!("the GPU tests need CUDA device 0: {e:?}"));
    let (ids, mask, rows, seq_len) = padded_batch();
    let hidden = model.forward_hidden(&ids, &mask, rows, seq_len).unwrap();
    let norm = PoolNorm { pooling: Mean, normalization: Normalization::L2, dim };
    let pooled = pool_on_device(&hidden, &mask, &norm).unwrap();
    let gpu: Vec<f32> = pooled.tensor.flatten_all().unwrap().to_vec1().unwrap();
    let cpu = cpu_pooled(&ids, &mask, rows, seq_len);
    for (g, c) in gpu.chunks_exact(dim).zip(cpu.chunks_exact(dim)) {
        let similarity = cosine(g, c);
        assert!(similarity >= 0.999, "cosine {similarity}");
    }
}
