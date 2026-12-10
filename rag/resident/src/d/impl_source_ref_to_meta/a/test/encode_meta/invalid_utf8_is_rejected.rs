use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
#[cfg(test)]
use crate::d::impl_source_ref_to_meta::a::encode_meta::tests::raw::raw;
use std::result::Result::Err;

#[test]
fn invalid_utf8_is_rejected() {
    assert_eq!(
        decode_meta(&raw(&[0xff, 0xfe], 2, 1, 2)),
        Err(MetaError::Utf8)
    );
}
