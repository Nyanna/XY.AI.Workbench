use crate::a::meta_fields::MetaFields;
use crate::a::source_ref::SourceRef;
use std::convert::From;

impl From<MetaFields> for SourceRef {
    fn from(fields: MetaFields) -> Self {
        SourceRef {
            target_file: fields.target_file,
            char_start: fields.char_start,
            char_end: fields.char_end,
            extension: fields.extension,
        }
    }
}
