use crate::b::batch_info::BatchInfo;
use crate::a::batch_key::BatchKey;
use crate::b::batch_meta::BatchMeta;
use crate::h::op_meta::OpMeta;
use std::clone::Clone;
use std::option::Option;

impl BatchMeta for OpMeta {
    fn batch_key(&self) -> Option<BatchKey> {
        self.batch.as_ref().map(|b| b.key.clone())
    }

    fn seq_lengths(&self) -> &[usize] {
        self.batch.as_ref().map_or(&[], |b| b.seq_lengths.as_slice())
    }
}
