use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::d::encode_meta_parts::encode_meta_parts;
use std::result::Result::Err;

#[test]
fn short_extension_length_is_truncated() {
    let mut bytes = encode_meta_parts("ab", 1, 2);
    bytes.extend_from_slice(&[1, 0, 0]);
    assert!(matches!(decode_meta(&bytes), Err(MetaError::Truncated { .. })));
}
