use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::arena::Arena;
use crate::e::loaded_weights::LoadedWeights;
use crate::d::tensor_ref::TensorRef;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::region_weight::regionWeight;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::sample_weight::sampleWeight;
#[cfg(test)]
use crate::m::impl_vram_manager_stage_weights::b::impl_weight_file_copy_to_arena::impl_weight_file_copy_to_arena::tests::weights_arena::weights_arena;
use std::borrow::ToOwned;
use std::ops::Index;
use std::sync::Mutex;
use std::vec::Vec;

#[test]
fn copy_aligned_and_verbatim() {
    let (p, _) = sampleWeight();
    let w = WeightFile::open(&p).unwrap();
    let r = regionWeight(2048);
    let calls = Mutex::new(Vec::new());
    let sel = |n: &str| {
        calls.lock().unwrap().push(n.to_owned());
        true
    };
    let lw = w.copy_to_arena(&weights_arena(2048), &r, 10, &sel).unwrap();
    assert_eq!(calls.lock().unwrap().len(), 3);
    assert_eq!(lw.tensors[0].0, "a");
    assert_eq!(lw.get("a").unwrap().offset_bytes(), 256);
    assert_eq!(lw.get("z").unwrap().offset_bytes(), 512);
    assert_eq!(lw.get("b").unwrap().offset_bytes(), 512);
    assert_eq!(lw.end_offset, 520);
    for n in ["a", "b"] {
        let raw = w.raw_bytes(n).unwrap();
        let mut dst = vec![0u8; raw.len()];
        r.read(lw.get(n).unwrap().offset_bytes(), &mut dst).unwrap();
        assert_eq!(dst, raw);
    }
    let mut pad = [0u8; 1];
    r.read(300, &mut pad).unwrap();
    assert_eq!(pad[0], 0xEE);
    std::fs::remove_file(&p).ok();
}
