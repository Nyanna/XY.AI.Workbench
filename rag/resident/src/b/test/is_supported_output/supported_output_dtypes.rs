use crate::a::d_type_d::DTypeD;
use crate::b::is_supported_output::is_supported_output;

#[test]
fn supported_output_dtypes() {
    for d in [DTypeD::F32, DTypeD::F16, DTypeD::BF16] {
        assert!(is_supported_output(d));
    }
    for d in [DTypeD::U8, DTypeD::U32, DTypeD::I64] {
        assert!(! is_supported_output(d));
    }
}
