use crate::a::d_type::DType;
use crate::a::device_kind::DeviceKind;
#[cfg(test)]
use crate::e::precision_capabilities::precision_capabilities::tests::kinds::KINDS;
use crate::c::has_scoring_kernel::has_scoring_kernel;

#[test]
fn kernel_presence() {
    for k in KINDS {
        assert!(!has_scoring_kernel(k, DType::BF16));
        assert!(!has_scoring_kernel(k, DType::U8));
        assert!(!has_scoring_kernel(k, DType::U32));
        assert!(!has_scoring_kernel(k, DType::I64));
        assert!(has_scoring_kernel(k, DType::F32));
    }
    assert!(!has_scoring_kernel(DeviceKind::Cpu, DType::F16));
    assert!(has_scoring_kernel(DeviceKind::Gpu, DType::F16));
}
