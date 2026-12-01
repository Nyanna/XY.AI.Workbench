use crate::d::capability_config::CapabilityConfig;
use crate::a::compute_capability::ComputeCapability;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::fake_probe::FakeProbe;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn gpu_errors() {
    let cfg = CapabilityConfig::default();
    assert_eq!(
        detect_capabilities(DeviceHandle::Gpu(0), None, & cfg),
        Err(DetectError::NoGpuSupport)
    );
    let probe = FakeProbe { cc: None, name: None };
    assert_eq!(
        detect_capabilities(DeviceHandle::Gpu(0), Some(& probe), & cfg),
        Err(DetectError::NoDeviceContext)
    );
}
