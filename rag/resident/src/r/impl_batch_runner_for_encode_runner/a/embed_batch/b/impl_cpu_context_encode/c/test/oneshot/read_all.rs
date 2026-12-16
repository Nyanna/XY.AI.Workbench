use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::layout_layout::LayoutLayout;
use crate::d::tensor_ref::TensorRef;
use std::vec::Vec;

pub(crate) fn read_all(t: &TensorRef) -> Vec<u8> {
    let mut buf = vec![0u8; t.layout().byte_len()];
    if !buf.is_empty() {
        t.region().read(t.offset_bytes(), &mut buf).unwrap();
    }
    buf
}
