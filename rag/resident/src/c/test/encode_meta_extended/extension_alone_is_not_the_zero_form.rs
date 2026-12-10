use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::c::decode_meta::decode_meta::decode_meta;
use crate::c::encode_meta_extended::encode_meta_extended;

#[test]
fn extension_alone_is_not_the_zero_form() {
    let bytes = encode_meta_extended("", 0, 0, &[7]);
    assert!(!bytes.is_empty());
    assert_eq!(decode_meta(&bytes).unwrap().extension, vec![7]);
}
