use crate::a::batch::Batch;
use std::iter::Iterator;
use std::vec::Vec;

impl Batch {
    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            (self.input_ids.len() + self.attention_mask.len()) * 4,
        );
        for v in self.input_ids.iter().chain(self.attention_mask.iter()) {
            out.extend_from_slice(&v.to_le_bytes());
        }
        out
    }
}

#[cfg(test)]
#[path = "test/impl_batch_to_bytes.rs"]
mod tests;
