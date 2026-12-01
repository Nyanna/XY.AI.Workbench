use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::write_file_weight::write_fileWeight;

#[test]
fn empty_header_is_valid() {
    let p = write_fileWeight("{}", &[]);
    let w = WeightFile::open(&p).unwrap();
    assert!(w.tensors().is_empty());
    std::fs::remove_file(&p).ok();
}
