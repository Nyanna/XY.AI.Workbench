use crate::a::meta_error::MetaError;
use crate::a::meta_fields::MetaFields;
use crate::a::source_ref::SourceRef;
use crate::c::decode_meta::decode_meta::decode_meta;
use std::convert::From;
use std::result::Result;

impl SourceRef {
    pub(crate) fn from_meta(bytes: &[u8]) -> Result<SourceRef, MetaError> {
        crate::c::decode_meta::decode_meta::decode_meta(bytes).map(SourceRef::from)
    }
}

#[cfg(test)]
#[path = "test/impl_source_ref_from_meta.rs"]
mod tests;
