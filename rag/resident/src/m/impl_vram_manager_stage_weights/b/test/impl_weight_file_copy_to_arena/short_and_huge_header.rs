use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::tests::temp_path_weight::temp_pathWeight;
use std::result::Result::Err;
use std::fs::remove_file;
use std::fs::write;

#[test]
fn short_and_huge_header() {
    let p = temp_pathWeight();
    write(&p, [1u8, 2, 3]).unwrap();
    assert!(matches!(WeightFile::open(& p), Err(WeightError::InvalidFormat { .. })));
    write(&p, u64::MAX.to_le_bytes()).unwrap();
    assert!(matches!(WeightFile::open(& p), Err(WeightError::InvalidFormat { .. })));
    remove_file(&p).ok();
    assert!(matches!(WeightFile::open(& p), Err(WeightError::Io { .. })));
}
