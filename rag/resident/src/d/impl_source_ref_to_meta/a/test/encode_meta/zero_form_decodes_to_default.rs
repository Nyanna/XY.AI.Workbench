use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::d::impl_source_ref_to_meta::a::encode_meta::encode_meta;
#[cfg(test)]
use crate::d::impl_source_ref_to_meta::a::encode_meta::tests::raw::raw;
use std::default::Default;
use std::result::Result::Ok;

#[test]
fn zero_form_decodes_to_default() {
    let zero = raw(b"", 0, 0, 0);
    assert_eq!(zero.len(), 24);
    assert_eq!(decode_meta(&zero), Ok(MetaFields::default()));
    assert!(encode_meta(&MetaFields::default()).is_empty());
}
