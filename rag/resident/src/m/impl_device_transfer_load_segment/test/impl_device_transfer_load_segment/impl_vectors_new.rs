#[cfg(test)]
use crate::m::impl_device_transfer_load_segment::impl_device_transfer_load_segment::tests::vectors::Vectors;
use std::cell::Cell;
use std::iter::Iterator;

impl Vectors {
    pub(crate) fn new(lens: &[(u64, usize)]) -> Vectors {
        Vectors {
            data: lens.iter().map(|&(id, len)| (id, vec![id as u8 + 1; len])).collect(),
            reads: Cell::new(0),
        }
    }
}
