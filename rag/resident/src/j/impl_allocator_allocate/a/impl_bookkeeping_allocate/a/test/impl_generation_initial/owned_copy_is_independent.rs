use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::bytes_f32::bytes_f32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::cpu_f32::cpu_f32;

#[test]
fn owned_copy_is_independent() {
    let a = cpu_f32(vec![1.0, 2.0, 3.0, 4.0], &[2, 2]);
    let c = a.to_owned_copy().unwrap();
    assert!(! c.is_borrowed());
    assert_eq!(c.to_host_bytes().unwrap(), a.to_host_bytes().unwrap());
    c.write_from(&cpu_f32(vec![9.0; 4], &[2, 2])).unwrap();
    assert_eq!(bytes_f32(& a.to_host_bytes().unwrap()), vec![1.0, 2.0, 3.0, 4.0]);
    assert_eq!(bytes_f32(& c.to_host_bytes().unwrap()), vec![9.0; 4]);
}
