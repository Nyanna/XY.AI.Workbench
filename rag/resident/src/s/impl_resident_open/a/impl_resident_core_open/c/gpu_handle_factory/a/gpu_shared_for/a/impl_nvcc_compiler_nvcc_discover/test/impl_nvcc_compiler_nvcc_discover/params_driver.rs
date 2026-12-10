#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_nvcc_compiler_nvcc_discover::impl_nvcc_compiler_nvcc_discover::tests::count::COUNT;
use std::vec::Vec;

pub(crate) fn paramsDriver(out: u64, value: u32, spin: u64) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(24);
    bytes.extend_from_slice(&out.to_ne_bytes());
    bytes.extend_from_slice(&value.to_ne_bytes());
    bytes.extend_from_slice(&COUNT.to_ne_bytes());
    bytes.extend_from_slice(&spin.to_ne_bytes());
    bytes
}
