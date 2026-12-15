use crate::b::advice_target::AdviceTarget;
use crate::b::arena_bytes::ArenaBytes;
use crate::d::index::Index;
use crate::e::index_arena_source::IndexArenaSource;
use crate::b::index_error::IndexError;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::b::byte_range::ByteRange as IndexByteRange;
use std::option::Option::None;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use crate::b::arena_bytes::ArenaBytes::Ordinary;

impl IndexArenaSource for MemSource {
    fn advice_target(&self) -> Option<Arc<dyn AdviceTarget>> {
        None
    }

    fn index(&self) -> &dyn Index {
        self
    }

    fn range_bytes(&self, range: &IndexByteRange) -> Result<ArenaBytes<'_>, IndexError> {
        let start = range.offset as usize;
        Ok(Ordinary(&self.blob[start..start + range.len as usize]))
    }
}
