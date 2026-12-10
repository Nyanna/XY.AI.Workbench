use crate::a::batch_key::BatchKey;
use crate::b::batch_meta::BatchMeta;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::impl_processor_start_workers::tests::meta::Meta;
use std::option::Option::None;
use std::option::Option;

impl BatchMeta for Meta {
    fn batch_key(&self) -> Option<BatchKey> {
        None
    }

    fn seq_lengths(&self) -> &[usize] {
        &[]
    }
}
