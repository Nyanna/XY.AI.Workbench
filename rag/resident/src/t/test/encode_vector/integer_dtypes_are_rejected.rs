use crate::a::d_type::DType;
use crate::t::decode_vector::decode_vector;
use crate::t::encode_vector::encode_vector;
use crate::t::resident_error::ResidentError;

#[test]
fn integer_dtypes_are_rejected() {
    for dtype in [DType::U8, DType::U32, DType::I64] {
        assert!(matches!(encode_vector(dtype, &[1.0]), Err(ResidentError::Index(_))));
        assert!(matches!(decode_vector(dtype, &[0; 8]), Err(ResidentError::Index(_))));
    }
}
