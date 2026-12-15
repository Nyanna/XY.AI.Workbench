use crate::a::d_type_d::DTypeD;
use crate::a::resident_error::ResidentError;
use crate::b::decode_vector::decode_vector;
use crate::n::index_write_step::a::encode_vector::encode_vector;
use std::result::Result::Err;

#[test]
fn integer_dtypes_are_rejected() {
    for dtype in [DTypeD::U8, DTypeD::U32, DTypeD::I64] {
        assert!(matches!(encode_vector(dtype, &[1.0]), Err(ResidentError::Index(_))));
        assert!(matches!(decode_vector(dtype, &[0; 8]), Err(ResidentError::Index(_))));
    }
}
