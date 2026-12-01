#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::mem_source::MemSource;
use std::iter::Iterator;
use std::option::Option::Some;
use std::sync::Arc;

impl MemSource {
    pub(crate) fn uniform(count: usize, len: usize, ranged: bool) -> Arc<MemSource> {
        let vectors = (0..count).map(|i| Some(vec![i as u8 + 1; len])).collect();
        MemSource::new(vectors, ranged)
    }
}
