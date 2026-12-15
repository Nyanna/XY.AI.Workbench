use crate::a::adapter_error::AdapterError;
use crate::a::lib_tensor::LibTensor;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::bytes_f32::bytes_f32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::cpu_f32::cpu_f32;
use crate::j::impl_allocator_allocate::a::impl_bookkeeping_allocate::a::impl_generation_initial::tests::run_library::runLibrary;
use std::iter::Iterator;
use std::ops::Index;

#[test]
fn kernel_matmul_batched_and_rectangular() {
    let a = cpu_f32((0..12).map(|x| x as f32).collect(), &[2, 2, 3]);
    let b = cpu_f32(vec![1.0; 12], &[2, 3, 2]);
    let out = runLibrary("matmul", &[a, b]).unwrap();
    assert_eq!(out[0].dims(), & [2, 2, 2]);
    assert_eq!(
        bytes_f32(& out[0].to_host_bytes().unwrap()), vec![3.0, 3.0, 12.0, 12.0, 21.0,
        21.0, 30.0, 30.0]
    );
}
