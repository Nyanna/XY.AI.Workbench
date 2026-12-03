use crate::a::d_type::DType;
use crate::a::device_kind::DeviceKind;
use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use crate::b::pool_norm::PoolNorm;
use crate::b::transformer_model::TransformerModel;
use crate::t::pool_on_device::pool_on_device;
use crate::t::resident_fixtures::cosine::cosine;
use crate::t::resident_fixtures::cpu_pooled::cpu_pooled;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::padded_batch::padded_batch;

/// A half precision encoder rounds every activation to an 11 bit mantissa (relative error up
/// to 2^-11 per operation over 12 layers); the pooled direction must still agree.
#[test]
fn f16_gpu_vectors_stay_close_to_the_cpu_reference() {
    let mut descriptor = e5_descriptor();
    descriptor.compute_dtypes.gpu = DType::F16;
    let dim = descriptor.dimension;
    let model = TransformerModel::load(&descriptor, DeviceKind::Gpu)
        .unwrap_or_else(|e| panic!("the GPU tests need CUDA device 0: {e:?}"));
    let (ids, mask, rows, seq_len) = padded_batch();
    let hidden = model.forward_hidden(&ids, &mask, rows, seq_len).unwrap();
    let norm = PoolNorm { pooling: Pooling::Mean, normalization: Normalization::L2, dim };
    let pooled = pool_on_device(&hidden, &mask, &norm).unwrap();
    let gpu: Vec<f32> = pooled.tensor.flatten_all().unwrap().to_vec1().unwrap();
    let cpu = cpu_pooled(&ids, &mask, rows, seq_len);
    for (g, c) in gpu.chunks_exact(dim).zip(cpu.chunks_exact(dim)) {
        let similarity = cosine(g, c);
        assert!(similarity >= 0.999, "cosine {similarity}");
    }
}
