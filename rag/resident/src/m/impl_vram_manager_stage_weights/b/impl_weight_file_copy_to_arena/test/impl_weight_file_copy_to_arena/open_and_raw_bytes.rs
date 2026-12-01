use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::sample_weight::sampleWeight;
use std::ops::Index;
use std::result::Result::Err;

#[test]
fn open_and_raw_bytes() {
    let (p, data) = sampleWeight();
    let w = WeightFile::open(&p).unwrap();
    assert_eq!(w.tensors().len(), 3);
    assert_eq!(w.raw_bytes("a").unwrap(), & data[0..3]);
    assert_eq!(w.raw_bytes("b").unwrap(), & data[3..11]);
    assert_eq!(w.raw_bytes("a").unwrap().as_ptr(), w.raw_bytes("a").unwrap().as_ptr());
    assert!(matches!(w.raw_bytes("q"), Err(WeightError::NotFound { .. })));
    assert_eq!(w.info("b").unwrap().shape, vec![2]);
    std::fs::remove_file(&p).ok();
}
