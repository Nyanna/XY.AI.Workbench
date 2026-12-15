use crate::a::d_type_d::DTypeD;
use crate::a::device_kind::DeviceKind;
use crate::e::precision_capabilities::precision_capabilities::tests::kinds::KINDS;
use crate::c::has_scoring_kernel::has_scoring_kernel;

#[test]
fn kernel_presence() {
    for k in KINDS {
        assert!(!has_scoring_kernel(k, DTypeD::BF16));
        assert!(!has_scoring_kernel(k, DTypeD::U8));
        assert!(!has_scoring_kernel(k, DTypeD::U32));
        assert!(!has_scoring_kernel(k, DTypeD::I64));
        assert!(has_scoring_kernel(k, DTypeD::F32));
    }
    assert!(!has_scoring_kernel(DeviceKind::CpuKind, DTypeD::F16));
    assert!(has_scoring_kernel(DeviceKind::GpuKind, DTypeD::F16));
}
