use crate::a::device_kind::DeviceKind;
use crate::a::lib_tensor::LibTensor;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::padded_batch::padded_batch;
use std::vec::Vec;
use crate::a::device_kind::DeviceKind::GpuKind;

#[test]
fn hidden_states_stay_on_the_device_and_equal_encode() {
    let descriptor = e5_descriptor();
    let model = TransformerModel::load(&descriptor, GpuKind)
        .unwrap_or_else(|e| panic!("the GPU tests need CUDA device 0: {e:?}"));
    let (ids, mask, rows, seq_len) = padded_batch();
    let hidden = model.forward_hidden(&ids, &mask, rows, seq_len).unwrap();
    assert!(hidden.tensor.device().is_cuda());
    assert_eq!(hidden.tensor.dims(), &[rows, seq_len, descriptor.dimension]);
    let on_host: Vec<f32> = hidden.tensor.flatten_all().unwrap().to_vec1().unwrap();
    assert_eq!(on_host, model.encode(&ids, &mask, rows, seq_len).unwrap());
}
