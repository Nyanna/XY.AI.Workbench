use crate::a::meta_fields::MetaFields;
use crate::d::impl_source_ref_to_meta::a::encode_meta::encode_meta;
use crate::d::encode_meta_parts::encode_meta_parts;
#[cfg(test)]
use crate::d::impl_source_ref_to_meta::a::encode_meta::tests::fields::fields;

#[test]
fn encode_parts_equals_encode() {
    let f = fields("x/y", 4, 8);
    assert_eq!(encode_meta(&f), encode_meta_parts("x/y", 4, 8));
}
