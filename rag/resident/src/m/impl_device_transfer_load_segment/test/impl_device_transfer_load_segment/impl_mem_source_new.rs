#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use crate::a::stamp::Stamp;
use crate::b::stamp_signal::StampSignal;
use std::option::Option;
use std::sync::Arc;
use std::vec::Vec;

impl MemSource {
    pub(crate) fn new(vectors: Vec<Option<Vec<u8>>>, ranged: bool) -> Arc<MemSource> {
        let mut blob = Vec::new();
        let mut starts = Vec::new();
        for v in &vectors {
            starts.push(blob.len());
            blob.extend_from_slice(v.as_deref().unwrap_or(&[]));
        }
        Arc::new(MemSource {
            vectors,
            blob,
            starts,
            ranged,
            signal: StampSignal::new(Stamp(0)),
        })
    }
}
