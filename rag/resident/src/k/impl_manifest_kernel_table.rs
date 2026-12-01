use crate::a::addr::Addr;
use crate::a::generation::Generation;
use crate::i::manifest::Manifest;
use crate::h::manifest_inner::ManifestInner;
use crate::c::segment_spec::SegmentSpec;
use std::vec::Vec;

impl Manifest {
    pub(crate) fn kernel_table(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.len() * KERNEL_ENTRY_BYTES);
        for s in &self.inner.specs {
            out.extend_from_slice(&s.generation.0.to_le_bytes());
            out.extend_from_slice(&s.start.0.to_le_bytes());
            out.extend_from_slice(&s.slot_count.to_le_bytes());
            out.extend_from_slice(&s.slot_stride.to_le_bytes());
        }
        out
    }
}

pub(crate) const KERNEL_ENTRY_BYTES: usize = 24;
