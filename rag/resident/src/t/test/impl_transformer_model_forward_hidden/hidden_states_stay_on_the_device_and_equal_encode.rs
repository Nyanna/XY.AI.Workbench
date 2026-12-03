use crate::a::device_kind::DeviceKind;
use crate::b::transformer_model::TransformerModel;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::padded_batch::padded_batch;

#[test]
fn hidden_states_stay_on_the_device_and_equal_encode() {
    let descriptor = e5_descriptor();
    let model = TransformerModel::load(&descriptor, DeviceKind::Gpu)
        .unwrap_or_else(|e| panic!("the GPU tests need CUDA device 0: {e:?}"));
    let (ids, mask, rows, seq_len) = padded_batch();
    let hidden = model.forward_hidden(&ids, &mask, rows, seq_len).unwrap();
    assert!(hidden.tensor.device().is_cuda());
    assert_eq!(hidden.tensor.dims(), &[rows, seq_len, descriptor.dimension]);
    let on_host: Vec<f32> = hidden.tensor.flatten_all().unwrap().to_vec1().unwrap();
    assert_eq!(on_host, model.encode(&ids, &mask, rows, seq_len).unwrap());
}
