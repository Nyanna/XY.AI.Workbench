use crate::a::d_type::DType;
use crate::b::is_supported_output::is_supported_output;

#[test]
fn supported_output_dtypes() {
    for d in [DType::F32, DType::F16, DType::BF16] {
        assert!(is_supported_output(d));
    }
    for d in [DType::U8, DType::U32, DType::I64] {
        assert!(! is_supported_output(d));
    }
}
