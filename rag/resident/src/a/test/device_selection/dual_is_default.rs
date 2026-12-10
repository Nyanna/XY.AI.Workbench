use crate::a::device_selection::DeviceSelection;
use std::default::Default;

#[test]
fn dual_is_default() {
    assert_eq!(DeviceSelection::default(), DeviceSelection::Dual);
}
