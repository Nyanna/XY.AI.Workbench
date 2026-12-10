use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
#[cfg(test)]
use crate::d::impl_source_ref_to_meta::a::encode_meta::tests::raw::raw;
use std::result::Result::Err;

#[test]
fn huge_declared_length_does_not_overflow() {
    for declared in [u64::MAX, u64::MAX - 23, u64::MAX - 24, 1 << 63, 1 << 40] {
        let bytes = raw(b"ab", declared, 1, 2);
        match decode_meta(&bytes) {
            Err(MetaError::Truncated { needed, have }) => {
                assert_eq!(have, bytes.len());
                assert_eq!(needed, 24u64.saturating_add(declared));
            }
            other => panic!("{declared}: {other:?}"),
        }
    }
}
