use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::a::source_ref::SourceRef;
use crate::d::impl_source_ref_to_meta::a::encode_meta::encode_meta;
#[cfg(test)]
use crate::h::impl_snapshot_source_for_store_source::a::impl_source_ref_from_meta::tests::src::src;
use std::clone::Clone;
use std::convert::From;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn meta_round_trip_and_conversions() {
    let s = src();
    let bytes = s.to_meta();
    assert_eq!(
        bytes, crate::d::impl_source_ref_to_meta::a::encode_meta::encode_meta(&
        MetaFields { target_file : s.target_file.clone(), char_start : 3, char_end : 99,
        extension : Vec::new(), })
    );
    assert_eq!(SourceRef::from_meta(& bytes).unwrap(), s);
    let fields = MetaFields::from(&s);
    assert_eq!(SourceRef::from(fields), s);
    assert!(SourceRef::from_meta(& bytes[..bytes.len() - 1]).is_err());
}
