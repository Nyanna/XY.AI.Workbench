use crate::d::capability_config::CapabilityConfig;
use crate::a::detect_error::DetectError;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::fake_probe::FakeProbe;
use crate::f::detect_capabilities::detect_capabilities::detect_capabilities;
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::reference_probe::reference_probe;
use std::cmp::PartialEq;
use std::default::Default;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::vec::Vec;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::thread::spawn;

#[test]
fn concurrent_calls_are_independent() {
    let handles: Vec<_> = (0..4)
        .map(|_| {
            spawn(|| {
                let probe = reference_probe();
                detect_capabilities(
                        Gpu(0),
                        Some(&probe),
                        &CapabilityConfig::default(),
                    )
                    .unwrap()
            })
        })
        .collect();
    let results: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
    assert!(results.windows(2).all(| w | w[0] == w[1]));
}
