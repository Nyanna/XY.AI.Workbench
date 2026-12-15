use crate::a::d_type_d::DTypeD;
use crate::a::device_kind::DeviceKind;
use crate::b::scoring_dtypes::scoring_dtypes;

#[test]
fn dtype_tables() {
    assert_eq!(scoring_dtypes(DeviceKind::CpuKind), &[DTypeD::F32]);
    assert_eq!(scoring_dtypes(DeviceKind::GpuKind), &[DTypeD::F32, DTypeD::F16]);
}
