use crate::b::entry_data::EntryData;
use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
use std::default::Default;

impl Default for EntryData {
    fn default() -> Self {
        EntryData::new(SharedBytes::default(), SourceRef::default())
    }
}
