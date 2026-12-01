#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::write_file_weight::write_fileWeight;
use std::iter::Iterator;
use std::path::PathBuf;
use std::vec::Vec;

pub(crate) fn sampleWeight() -> (PathBuf, Vec<u8>) {
    let header = r#"{"__metadata__":{"a":"b"},"a":{"dtype":"U8","shape":[3],"data_offsets":[0,3]},"z":{"dtype":"U8","shape":[0],"data_offsets":[3,3]},"b":{"dtype":"F32","shape":[2],"data_offsets":[3,11]}}"#;
    let data: Vec<u8> = (1..=11).collect();
    (write_fileWeight(header, &data), data)
}
