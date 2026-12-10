use crate::a::meta_fields::MetaFields;
use crate::a::source_ref::SourceRef;
use std::clone::Clone;
use std::convert::From;

impl From<&SourceRef> for MetaFields {
    fn from(source: &SourceRef) -> Self {
        MetaFields {
            target_file: source.target_file.clone(),
            char_start: source.char_start,
            char_end: source.char_end,
            extension: source.extension.clone(),
        }
    }
}
