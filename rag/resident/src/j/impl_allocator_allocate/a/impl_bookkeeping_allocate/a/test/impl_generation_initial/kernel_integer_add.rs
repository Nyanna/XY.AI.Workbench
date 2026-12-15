use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::cpu_u32::cpu_u32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::run_library::runLibrary;
use std::iter::Iterator;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn kernel_integer_add() {
    let out = runLibrary("add", &[cpu_u32(vec![1, 2], &[2]), cpu_u32(vec![3, 4], &[2])])
        .unwrap();
    let expected: Vec<u8> = [4u32, 6].iter().flat_map(|x| x.to_ne_bytes()).collect();
    assert_eq!(out[0].to_host_bytes().unwrap(), expected);
}
