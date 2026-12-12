use crate::a::batch_key::BatchKey;
use crate::b::batch_payload::BatchPayload;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::a::impl_worker_loop_new::tests::chunk_struct::Chunk;
use std::option::Option::None;
use std::option::Option;
use std::vec::Vec;

impl BatchPayload for Chunk {
    fn batch_key(&self) -> Option<BatchKey> {
        None
    }

    fn sequences(&self) -> &[Vec<u32>] {
        &[]
    }
}
