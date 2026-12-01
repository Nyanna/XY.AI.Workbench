use crate::c::encode_meta_parts::encode_meta_parts;
use std::ops::Index;

#[test]
fn layout_is_length_prefixed_little_endian() {
    let bytes = encode_meta_parts("ab", 0x0102, 0x0304);
    assert_eq!(bytes.len(), 24 + 2);
    assert_eq!(&bytes[..8], &2u64.to_le_bytes());
    assert_eq!(&bytes[8..10], b"ab");
    assert_eq!(&bytes[10..18], &0x0102u64.to_le_bytes());
    assert_eq!(&bytes[18..26], &0x0304u64.to_le_bytes());
}
