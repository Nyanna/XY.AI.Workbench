use crate::a::meta_fields::MetaFields;
use crate::c::encode_meta_parts::encode_meta_parts;
use std::vec::Vec;
pub(crate) fn encode_meta(fields: &MetaFields) -> Vec<u8> {
    encode_meta_extended(
        &fields.target_file,
        fields.char_start,
        fields.char_end,
        &fields.extension,
    )
}
#[cfg(test)]
#[path = "test/encode_meta.rs"]
mod tests;
use crate::c::encode_meta_extended::encode_meta_extended;
