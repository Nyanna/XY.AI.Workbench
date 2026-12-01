#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::buffer::Buffer;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::count::COUNT;
#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::rig_driver::RigDriver;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn expect(rig: &RigDriver, base: u32) {
    let got = rig.buffer.read(COUNT as usize);
    let want: Vec<u32> = (0..COUNT).map(|i| base + i).collect();
    assert_eq!(got, want);
}
