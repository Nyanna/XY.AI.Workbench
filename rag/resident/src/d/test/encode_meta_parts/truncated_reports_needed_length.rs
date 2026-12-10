use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::d::encode_meta_parts::encode_meta_parts;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn truncated_reports_needed_length() {
    let bytes = encode_meta_parts("hello", 1, 2);
    assert_eq!(
        decode_meta(&bytes[..bytes.len() - 1]),
        Err(MetaError::Truncated {
            needed: bytes.len() as u64,
            have: bytes.len() - 1
        })
    );
}
