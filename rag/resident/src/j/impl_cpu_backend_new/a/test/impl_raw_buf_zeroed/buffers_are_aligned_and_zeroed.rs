use crate::b::buffer_align::BUFFER_ALIGN;
use crate::c::rounded_len::a::max_align_memory::MAX_ALIGNMemory;
use crate::a::raw_buf::RawBuf;
use std::iter::Iterator;

#[test]
fn buffers_are_aligned_and_zeroed() {
    let raw = RawBuf::zeroed(1000).unwrap();
    assert_eq!(raw.as_slice().as_ptr() as usize % BUFFER_ALIGN, 0);
    assert_eq!(BUFFER_ALIGN as u64, MAX_ALIGNMemory);
    assert!(raw.as_slice().iter().all(|& x | x == 0));
    assert!(RawBuf::zeroed(0).unwrap().as_slice().is_empty());
}
