use crate::a::access_method::AccessMethod::Range;
use crate::b::index_error::IndexError::Backend;
use crate::b::index_error::IndexError::Unsupported;
use crate::a::access_method::AccessMethod;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::b::payload_index::PayloadIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::id_device::idDevice;
use crate::b::byte_range::ByteRange as IndexByteRange;
use std::clone::Clone;
use std::convert::From;
use std::convert::Into;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Index for MemSource {
    fn access_methods(&self) -> &[AccessMethod] {
        if self.ranged { &[Range] } else { &[] }
    }

    fn byte_ranges(
        &self,
        first: EntryId,
        last: EntryId,
    ) -> Result<Vec<IndexByteRange>, IndexError> {
        if !self.ranged {
            return Err(Unsupported(Range));
        }
        let (a, b) = (first.0 as usize, last.0 as usize);
        let end = self.starts[b] + self.vectors[b].as_ref().map_or(0, Vec::len);
        Ok(
            vec![
                IndexByteRange { first, count : (b - a + 1) as u64, offset : self
                .starts[a] as u64, len : (end - self.starts[a]) as u64, }
            ],
        )
    }

    fn delete(&self, _: EntryId) -> Result<Option<Stamp>, IndexError> {
        Err(Backend("read only".into()))
    }

    fn dtype(&self) -> DTypeD {
        DTypeD::U8
    }

    fn read(&self, entry: EntryId) -> PayloadIndex {
        match self.vectors.get(entry.0 as usize) {
            Some(Some(v)) => {
                PayloadIndex {
                    vector: SharedBytes::from(v.clone()),
                    meta: SharedBytes::default(),
                }
            }
            _ => PayloadIndex::default(),
        }
    }

    fn stamp(&self, entry: EntryId) -> Option<Stamp> {
        self.vectors.get(entry.0 as usize)?.as_ref().map(|_| Stamp(entry.0 + 1))
    }

    fn stamps(&self) -> Vec<(EntryId, Stamp)> {
        (0..self.vectors.len() as u64)
            .filter_map(|i| self.stamp(idDevice(i)).map(|s| (idDevice(i), s)))
            .collect()
    }

    fn subscribe(&self) -> StampObserver {
        self.signal.observer()
    }

    fn write(&self, _: EntryId, _: PayloadRef<'_>) -> Result<Stamp, IndexError> {
        Err(Backend("read only".into()))
    }
}
