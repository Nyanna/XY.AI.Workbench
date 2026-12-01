use crate::a::batch_key::BatchKey;
use crate::b::batch_meta::BatchMeta;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::meta_subengine::MetaSubengine;
use std::option::Option::None;
use std::option::Option;

impl BatchMeta for MetaSubengine {
    fn batch_key(&self) -> Option<BatchKey> {
        None
    }

    fn seq_lengths(&self) -> &[usize] {
        &[]
    }
}
