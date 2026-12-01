#[cfg(test)]
use crate::g::impl_gpu_launcher_for_driver_launcher_driver::a::driver_launcher_driver::tests::count::COUNT;
use std::vec::Vec;

pub(crate) fn paramsDriver(out: u64, value: u32, spin: u64) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(24);
    bytes.extend_from_slice(&out.to_ne_bytes());
    bytes.extend_from_slice(&value.to_ne_bytes());
    bytes.extend_from_slice(&COUNT.to_ne_bytes());
    bytes.extend_from_slice(&spin.to_ne_bytes());
    bytes
}
