use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::temp_path_weight::temp_pathWeight;
use std::result::Result::Err;

#[test]
fn short_and_huge_header() {
    let p = temp_pathWeight();
    std::fs::write(&p, [1u8, 2, 3]).unwrap();
    assert!(matches!(WeightFile::open(& p), Err(WeightError::InvalidFormat { .. })));
    std::fs::write(&p, u64::MAX.to_le_bytes()).unwrap();
    assert!(matches!(WeightFile::open(& p), Err(WeightError::InvalidFormat { .. })));
    std::fs::remove_file(&p).ok();
    assert!(matches!(WeightFile::open(& p), Err(WeightError::Io { .. })));
}
