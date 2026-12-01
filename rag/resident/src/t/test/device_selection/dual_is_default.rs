use crate::t::device_selection::DeviceSelection;

#[test]
fn dual_is_default() {
    assert_eq!(DeviceSelection::default(), DeviceSelection::Dual);
}
