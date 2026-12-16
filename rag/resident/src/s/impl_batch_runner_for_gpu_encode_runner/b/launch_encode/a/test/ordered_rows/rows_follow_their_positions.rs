use crate::a::lib_tensor::LibTensor;
use crate::s::impl_batch_runner_for_gpu_encode_runner::b::launch_encode::a::ordered_rows::ordered_rows;
use candle_core::Device;
use candle_core::Tensor;

#[test]
fn rows_follow_their_positions() {
    let device = Device::new_cuda(0).expect("CUDA device 0 is needed");
    let first = Tensor::from_vec(vec![1f32, 1.0, 2.0, 2.0], (2, 2), &device).unwrap();
    let second = Tensor::from_vec(vec![3f32, 3.0], (1, 2), &device).unwrap();
    let groups = vec![
        (vec![2, 0], LibTensor { tensor: first, borrowed: false }),
        (vec![1], LibTensor { tensor: second, borrowed: false }),
    ];
    let ordered = ordered_rows(&groups, 3).unwrap();
    assert_eq!(
        ordered.tensor.to_vec2::<f32>().unwrap(),
        vec![vec![2.0, 2.0], vec![3.0, 3.0], vec![1.0, 1.0]]
    );
    assert!(ordered_rows(&groups, 4).is_err(), "a row without pooled values is rejected");
}
