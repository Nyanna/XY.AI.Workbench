#[cfg(test)]
use crate::b::impl_d_type_to_safetensors::tests::all_layout::ALLLayout;
use crate::a::d_type::DType;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn sizes_and_float() {
    let sizes: Vec<usize> = ALLLayout.iter().map(|d| d.size_in_bytes()).collect();
    assert_eq!(sizes, vec![4, 2, 2, 1, 4, 8]);
    assert!(DType::BF16.is_float());
    assert!(!DType::I64.is_float());
}
