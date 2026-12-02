use crate::a::d_type::DType;
use crate::t::decode_vector::decode_vector;
use crate::t::resident_error::ResidentError;

#[test]
fn partial_values_are_rejected() {
    assert!(matches!(decode_vector(DType::F16, &[0; 3]), Err(ResidentError::Index(_))));
    assert!(matches!(decode_vector(DType::F32, &[0; 6]), Err(ResidentError::Index(_))));
    assert!(decode_vector(DType::F16, &[]).unwrap().is_empty());
}
