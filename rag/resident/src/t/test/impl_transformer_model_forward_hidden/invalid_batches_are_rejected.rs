use crate::a::device_kind::DeviceKind;
use crate::b::transformer_model::TransformerModel;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;

#[test]
fn invalid_batches_are_rejected() {
    let model = TransformerModel::load(&e5_descriptor(), DeviceKind::Cpu).unwrap();
    assert!(model.forward_hidden(&[], &[], 0, 4).is_err());
    assert!(model.forward_hidden(&[0, 1], &[1], 1, 2).is_err());
    assert!(model.forward_hidden(&[0, u32::MAX], &[1, 1], 1, 2).is_err());
    let long = vec![0u32; 513];
    assert!(model.forward_hidden(&long, &long, 1, 513).is_err());
}
