#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::temp_path_weight::temp_pathWeight;
use std::path::PathBuf;

pub(crate) fn write_fileWeight(header: &str, data: &[u8]) -> PathBuf {
    let p = temp_pathWeight();
    let mut bytes = (header.len() as u64).to_le_bytes().to_vec();
    bytes.extend_from_slice(header.as_bytes());
    bytes.extend_from_slice(data);
    std::fs::write(&p, bytes).unwrap();
    p
}
