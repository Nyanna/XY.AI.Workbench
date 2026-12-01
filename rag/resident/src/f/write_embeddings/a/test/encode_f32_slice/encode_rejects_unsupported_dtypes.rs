use crate::a::d_type::DType;
use crate::d::output_error::OutputError;
use crate::f::write_embeddings::a::encode_f32_slice::encode_f32_slice;
use std::result::Result::Err;

#[test]
fn encode_rejects_unsupported_dtypes() {
    for d in [DType::U8, DType::U32, DType::I64] {
        assert_eq!(encode_f32_slice(& [1.0], d), Err(OutputError::Incompatible(d)));
    }
}
