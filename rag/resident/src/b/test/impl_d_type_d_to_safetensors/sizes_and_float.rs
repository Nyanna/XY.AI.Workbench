use crate::b::impl_d_type_d_to_safetensors::tests::all_layout::ALLLayout;
use crate::a::d_type_d::DTypeD;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn sizes_and_float() {
    let sizes: Vec<usize> = ALLLayout.iter().map(|d| d.size_in_bytes()).collect();
    assert_eq!(sizes, vec![4, 2, 2, 1, 4, 8]);
    assert!(DTypeD::BF16.is_float());
    assert!(!DTypeD::I64.is_float());
}
