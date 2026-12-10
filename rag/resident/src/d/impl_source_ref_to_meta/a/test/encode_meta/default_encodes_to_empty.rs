use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::d::impl_source_ref_to_meta::a::encode_meta::encode_meta;
use crate::d::encode_meta_parts::encode_meta_parts;
use std::default::Default;
use std::result::Result::Ok;

#[test]
fn default_encodes_to_empty() {
    assert!(encode_meta(&MetaFields::default()).is_empty());
    assert!(encode_meta_parts("", 0, 0).is_empty());
    assert_eq!(decode_meta(&[]), Ok(MetaFields::default()));
}
