use crate::c::impl_fingerprint_detect::a::driver_info::DriverInfo;
#[cfg(test)]
use crate::c::impl_fingerprint_detect::impl_fingerprint_detect::tests::fake_driver::FakeDriver;
use std::clone::Clone;
use std::option::Option;
use std::string::String;

impl DriverInfo for FakeDriver {
    fn compute_capability(&self) -> Option<(u32, u32)> {
        self.1
    }

    fn driver_version(&self) -> Option<String> {
        self.2.clone()
    }

    fn gpu_name(&self) -> Option<String> {
        self.0.clone()
    }
}
