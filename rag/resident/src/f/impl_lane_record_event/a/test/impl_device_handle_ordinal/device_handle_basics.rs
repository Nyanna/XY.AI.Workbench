use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn device_handle_basics() {
    assert_eq!(DeviceHandle::CpuHandle.kind(), DeviceKind::CpuKind);
    assert_eq!(DeviceHandle::GpuHandle(2).kind(), DeviceKind::GpuKind);
    assert_eq!(DeviceHandle::GpuHandle(2).ordinal(), Some(2));
    assert_eq!(DeviceHandle::CpuHandle.ordinal(), None);
    assert_ne!(DeviceHandle::GpuHandle(0), DeviceHandle::CpuHandle);
    assert_eq!(DeviceHandle::CpuHandle.to_string(), "cpu");
    assert_eq!(DeviceHandle::GpuHandle(1).to_string(), "gpu:1");
}
