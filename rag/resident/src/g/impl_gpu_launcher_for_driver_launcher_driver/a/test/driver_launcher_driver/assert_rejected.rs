#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::buffer::Buffer;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::count::COUNT;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver::RigDriver;
use std::iter::Iterator;
use std::result::Result;
use std::string::String;

pub(crate) fn assert_rejected(rig: &RigDriver, result: Result<(), String>) {
    assert!(result.is_err());
    assert!(rig.buffer.read(COUNT as usize).iter().all(| w | * w == 0));
}
