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

#[test]
fn f32_gpu_vectors_match_the_cpu_reference() {
    let descriptor = e5_descriptor();
    let dim = descriptor.dimension;
    let model = TransformerModel::load(&descriptor, DeviceKind::Gpu)
        .unwrap_or_else(|e| panic!("the GPU tests need CUDA device 0: {e:?}"));
    let (ids, mask, rows, seq_len) = padded_batch();
    let hidden = model.forward_hidden(&ids, &mask, rows, seq_len).unwrap();
    let norm = PoolNorm { pooling: Pooling::Mean, normalization: Normalization::L2, dim };
    let pooled = pool_on_device(&hidden, &mask, &norm).unwrap();
    assert!(pooled.tensor.device().is_cuda());
    assert_eq!(pooled.tensor.dims(), &[rows, dim]);
    let gpu: Vec<f32> = pooled.tensor.flatten_all().unwrap().to_vec1().unwrap();
    let cpu = cpu_pooled(&ids, &mask, rows, seq_len);
    for (g, c) in gpu.chunks_exact(dim).zip(cpu.chunks_exact(dim)) {
        let similarity = cosine(g, c);
        assert!(similarity >= 0.999, "cosine {similarity}");
        let length = g.iter().map(|x| x * x).sum::<f32>().sqrt();
        assert!((length - 1.0).abs() < 1e-4, "length {length}");
    }
}
