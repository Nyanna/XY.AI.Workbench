use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::c::encode_meta_extended::encode_meta_extended;
use std::result::Result::Err;

#[test]
fn bytes_after_extension_are_trailing() {
    let mut bytes = encode_meta_extended("ab", 1, 2, &[1, 2, 3]);
    bytes.extend_from_slice(&[0, 0]);
    assert_eq!(decode_meta(&bytes), Err(MetaError::Trailing { extra: 2 }));
}
