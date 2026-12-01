use crate::a::entry_id::EntryId;
use crate::a::shared_bytes::SharedBytes;
#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::vectors::Vectors;
use std::clone::Clone;
use std::convert::From;
use std::ops::Index;

impl Vectors {
    pub(crate) fn read(&self, entry: EntryId) -> SharedBytes {
        self.reads.set(self.reads.get() + 1);
        SharedBytes::from(self.data[&entry.0].clone())
    }
}
