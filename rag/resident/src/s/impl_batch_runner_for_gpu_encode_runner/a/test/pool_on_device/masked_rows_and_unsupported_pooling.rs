use crate::a::lib_tensor::LibTensor;
use crate::a::normalization::Normalization;
use crate::b::pool_norm::PoolNorm;
use crate::a::pooling::Pooling;
use crate::s::impl_batch_runner_for_gpu_encode_runner::a::pool_on_device::pool_on_device;
use candle_core::Device;
use candle_core::Tensor;
use std::vec::Vec;
use candle_core::Device::Cpu;
use crate::a::normalization::Normalization::None;
use crate::a::pooling::Pooling::Mean;

#[test]
fn masked_rows_and_unsupported_pooling() {
    let values: Vec<f32> = vec![3.0, 4.0, 100.0, 100.0, 1.0, 1.0, 1.0, 1.0];
    let hidden = Tensor::from_vec(values, (2, 2, 2), &Cpu).unwrap();
    let hidden = LibTensor { tensor: hidden, borrowed: false };
    let norm = PoolNorm { pooling: Mean, normalization: Normalization::L2, dim: 2 };
    let pooled = pool_on_device(&hidden, &[1, 0, 0, 0], &norm).unwrap();
    let rows: Vec<Vec<f32>> = pooled.tensor.to_vec2().unwrap();
    assert_eq!(rows, vec![vec![0.6, 0.8], vec![0.0, 0.0]]);
    let plain = PoolNorm { normalization: None, ..norm };
    let pooled = pool_on_device(&hidden, &[1, 1, 1, 1], &plain).unwrap();
    assert_eq!(pooled.tensor.to_vec2::<f32>().unwrap(), vec![vec![51.5, 52.0], vec![1.0, 1.0]]);
    assert!(pool_on_device(&hidden, &[1, 1, 1], &norm).is_err());
    assert!(pool_on_device(&hidden, &[1, 1, 1, 1], &PoolNorm { pooling: Pooling::Cls, ..norm }).is_err());
}
