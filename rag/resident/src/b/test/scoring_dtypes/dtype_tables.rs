use crate::a::d_type::DType;
use crate::a::device_kind::DeviceKind;
use crate::b::scoring_dtypes::scoring_dtypes;

#[test]
fn dtype_tables() {
    assert_eq!(scoring_dtypes(DeviceKind::Cpu), &[DType::F32]);
    assert_eq!(scoring_dtypes(DeviceKind::Gpu), &[DType::F32, DType::F16]);
}
