use crate::a::meta_fields::MetaFields;
use crate::a::source_ref::SourceRef;
use crate::d::impl_source_ref_to_meta::a::encode_meta::encode_meta;
use std::convert::From;
use std::vec::Vec;

impl SourceRef {
    pub(crate) fn to_meta(&self) -> Vec<u8> {
        crate::d::impl_source_ref_to_meta::a::encode_meta::encode_meta(&MetaFields::from(self))
    }
}
