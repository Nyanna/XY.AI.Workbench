use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;

#[test]
fn device_handle_basics() {
    assert_eq!(DeviceHandle::Cpu.kind(), DeviceKind::Cpu);
    assert_eq!(DeviceHandle::Gpu(2).kind(), DeviceKind::Gpu);
    assert_eq!(DeviceHandle::Gpu(2).ordinal(), Some(2));
    assert_eq!(DeviceHandle::Cpu.ordinal(), None);
    assert_ne!(DeviceHandle::Gpu(0), DeviceHandle::Cpu);
    assert_eq!(DeviceHandle::Cpu.to_string(), "cpu");
    assert_eq!(DeviceHandle::Gpu(1).to_string(), "gpu:1");
}
