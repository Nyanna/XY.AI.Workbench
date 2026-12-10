use crate::a::source_ref::SourceRef;
use std::convert::Into;
use std::string::String;
use std::vec::Vec;

impl SourceRef {
    pub(crate) fn new(
        target_file: impl Into<String>,
        char_start: u64,
        char_end: u64,
    ) -> SourceRef {
        SourceRef {
            target_file: target_file.into(),
            char_start,
            char_end,
            extension: Vec::new(),
        }
    }
}
