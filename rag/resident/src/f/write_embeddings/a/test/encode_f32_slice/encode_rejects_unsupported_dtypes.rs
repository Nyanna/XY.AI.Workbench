use crate::a::d_type_d::DTypeD;
use crate::d::output_error::OutputError;
use crate::f::write_embeddings::a::encode_f32_slice::encode_f32_slice;
use std::result::Result::Err;

#[test]
fn encode_rejects_unsupported_dtypes() {
    for d in [DTypeD::U8, DTypeD::U32, DTypeD::I64] {
        assert_eq!(encode_f32_slice(& [1.0], d), Err(OutputError::Incompatible(d)));
    }
}
