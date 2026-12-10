use crate::a::kernel_params::KernelParams;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::params::params;
use std::convert::TryInto;
use std::ops::Index;

#[test]
fn serialized_bytes_follow_offsets() {
    let p = params(7, 12);
    let b = p.to_bytes();
    assert_eq!(u64::from_ne_bytes(b[0..8].try_into().unwrap()), 0x1000);
    assert_eq!(u64::from_ne_bytes(b[40..48].try_into().unwrap()), 0x6000);
    assert_eq!(u32::from_ne_bytes(b[48..52].try_into().unwrap()), 64);
    assert_eq!(u32::from_ne_bytes(b[52..56].try_into().unwrap()), 7);
    assert_eq!(u32::from_ne_bytes(b[56..60].try_into().unwrap()), 12);
    assert_eq!(u32::from_ne_bytes(b[60..64].try_into().unwrap()), 1);
    assert_eq!(u32::from_ne_bytes(b[64..68].try_into().unwrap()), 3);
    assert_eq!(u32::from_ne_bytes(b[68..72].try_into().unwrap()), 0);
}
