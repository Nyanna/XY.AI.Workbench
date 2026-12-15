use crate::a::device_kind::DeviceKind;
use crate::a::lib_tensor::LibTensor;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::a::device_kind::DeviceKind::CpuKind;

#[test]
fn invalid_batches_are_rejected() {
    let model = TransformerModel::load(&e5_descriptor(), CpuKind).unwrap();
    assert!(model.forward_hidden(&[], &[], 0, 4).is_err());
    assert!(model.forward_hidden(&[0, 1], &[1], 1, 2).is_err());
    assert!(model.forward_hidden(&[0, u32::MAX], &[1, 1], 1, 2).is_err());
    let long = vec![0u32; 513];
    assert!(model.forward_hidden(&long, &long, 1, 513).is_err());
}
