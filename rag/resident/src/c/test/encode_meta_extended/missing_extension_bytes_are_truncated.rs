use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::c::encode_meta_extended::encode_meta_extended;
use std::result::Result::Err;
use crate::a::meta_error::MetaError::Truncated;

#[test]
fn missing_extension_bytes_are_truncated() {
    let mut bytes = encode_meta_extended("ab", 1, 2, &[1, 2, 3]);
    bytes.pop();
    match decode_meta(&bytes) {
        Err(Truncated { needed, have }) => {
            assert_eq!(have, bytes.len());
            assert_eq!(needed, bytes.len() as u64 + 1);
        }
        other => panic!("unexpected {other:?}"),
    }
}
