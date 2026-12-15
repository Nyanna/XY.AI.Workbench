use crate::a::access_method::AccessMethod;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::b::byte_range::ByteRange as IndexByteRange;
use std::result::Result::Err;
use std::result::Result;
use std::vec::Vec;
use crate::a::access_method::AccessMethod::Range;
use crate::b::index_error::IndexError::Unsupported;

pub(crate) fn fetch_ranges(
    index: &dyn Index,
    first: EntryId,
    last: EntryId,
) -> Result<Vec<IndexByteRange>, IndexError> {
    if !index.access_methods().contains(&Range) {
        return Err(Unsupported(Range));
    }
    index.byte_ranges(first, last)
}
