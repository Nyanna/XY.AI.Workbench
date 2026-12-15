use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::d::encode_meta_parts::encode_meta_parts;
use std::ops::Index;
use std::result::Result::Err;
use crate::a::meta_error::MetaError::Truncated;

#[test]
fn every_proper_prefix_is_truncated() {
    let bytes = encode_meta_parts("hello", 1, 2);
    for len in 1..bytes.len() {
        match decode_meta(&bytes[..len]) {
            Err(Truncated { needed, have }) => {
                assert_eq!(have, len);
                assert!(needed > have as u64);
            }
            other => panic!("len {len}: {other:?}"),
        }
    }
}
