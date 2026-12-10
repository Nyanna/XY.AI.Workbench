use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::d::encode_meta_parts::encode_meta_parts;
use std::result::Result::Err;

#[test]
fn trailing_bytes_are_rejected() {
    let mut bytes = encode_meta_parts("hello", 1, 2);
    bytes.extend_from_slice(&3u64.to_le_bytes());
    bytes.extend_from_slice(&[0, 0, 0, 9, 9]);
    assert_eq!(decode_meta(& bytes), Err(MetaError::Trailing { extra : 2 }));
}
