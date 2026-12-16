use crate::a::adapter_error::AdapterError;
use crate::a::d_type_d::DTypeD;
use crate::a::lib_tensor::LibTensor;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::cpu_f32::cpu_f32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::f32_bytes_library::f32_bytesLibrary;
use std::clone::Clone;
use std::result::Result::Ok;

#[test]
fn from_lib_is_owned_and_reports_metadata() {
    let t = cpu_f32(vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0], &[2, 3]);
    assert!(! t.is_borrowed());
    assert_eq!(t.dims(), & [2, 3]);
    assert_eq!(t.dtype(), Ok(DTypeD::F32));
    assert_eq!(t.to_host_bytes().unwrap(), f32_bytesLibrary(& [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]));
    let lib = t.clone().into_lib();
    assert_eq!(lib.dims(), & [2, 3]);
    assert_eq!(t.lib().dims(), & [2, 3]);
}
