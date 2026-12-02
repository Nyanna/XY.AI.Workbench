use crate::a::meta_error::MetaError;
use crate::c::decode_meta::decode_meta;
use crate::c::encode_meta_extended::encode_meta_extended;
use crate::c::encode_meta_parts::encode_meta_parts;

#[test]
fn short_extension_length_is_truncated() {
    let mut bytes = encode_meta_parts("ab", 1, 2);
    bytes.extend_from_slice(&[1, 0, 0]);
    assert!(matches!(decode_meta(&bytes), Err(MetaError::Truncated { .. })));
}

#[test]
fn missing_extension_bytes_are_truncated() {
    let mut bytes = encode_meta_extended("ab", 1, 2, &[1, 2, 3]);
    bytes.pop();
    match decode_meta(&bytes) {
        Err(MetaError::Truncated { needed, have }) => {
            assert_eq!(have, bytes.len());
            assert_eq!(needed, bytes.len() as u64 + 1);
        }
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn bytes_after_extension_are_trailing() {
    let mut bytes = encode_meta_extended("ab", 1, 2, &[1, 2, 3]);
    bytes.extend_from_slice(&[0, 0]);
    assert_eq!(decode_meta(&bytes), Err(MetaError::Trailing { extra: 2 }));
}
