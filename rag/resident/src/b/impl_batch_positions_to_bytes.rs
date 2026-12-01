use crate::a::batch::Batch;
use std::vec::Vec;

impl Batch {
    pub(crate) fn positions_to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.positions.len() * 4);
        for v in &self.positions {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out
    }
}
