use crate::a::meta_fields::MetaFields;
use std::string::ToString;
use std::vec::Vec;

pub(crate) fn fields(name: &str, start: u64, end: u64) -> MetaFields {
    MetaFields {
        target_file: name.to_string(),
        char_start: start,
        char_end: end,
        extension: Vec::new(),
    }
}
