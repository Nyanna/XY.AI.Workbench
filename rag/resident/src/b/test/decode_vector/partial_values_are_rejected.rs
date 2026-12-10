use crate::a::d_type::DType;
use crate::a::resident_error::ResidentError;
use crate::b::decode_vector::decode_vector;
use std::result::Result::Err;

#[test]
fn partial_values_are_rejected() {
    assert!(matches!(decode_vector(DType::F16, &[0; 3]), Err(ResidentError::Index(_))));
    assert!(matches!(decode_vector(DType::F32, &[0; 6]), Err(ResidentError::Index(_))));
    assert!(decode_vector(DType::F16, &[]).unwrap().is_empty());
}
