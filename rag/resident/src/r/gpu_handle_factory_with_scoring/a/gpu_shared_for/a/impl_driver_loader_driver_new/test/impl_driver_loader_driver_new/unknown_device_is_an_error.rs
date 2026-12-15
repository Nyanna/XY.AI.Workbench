use crate::b::driver_loader_driver::DriverLoaderDriver;

#[test]
fn unknown_device_is_an_error() {
    assert!(DriverLoaderDriver::new(99).is_err());
}
