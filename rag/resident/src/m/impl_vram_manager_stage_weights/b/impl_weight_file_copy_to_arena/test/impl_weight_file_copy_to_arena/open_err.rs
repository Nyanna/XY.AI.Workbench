use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::write_file_weight::write_fileWeight;

pub(crate) fn open_err(header: &str, data: &[u8]) -> WeightError {
    let p = write_fileWeight(header, data);
    let r = WeightFile::open(&p);
    std::fs::remove_file(&p).ok();
    r.unwrap_err()
}
