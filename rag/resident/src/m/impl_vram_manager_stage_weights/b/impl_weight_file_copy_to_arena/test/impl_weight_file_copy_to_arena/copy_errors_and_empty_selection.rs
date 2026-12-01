use crate::a::access_error::AccessError;
use crate::c::access_region::AccessRegion;
use crate::b::arena::Arena;
use crate::a::arena_kind::ArenaKind;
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
use std::result::Result::Err;

#[test]
fn copy_errors_and_empty_selection() {
    let (p, _) = sampleWeight();
    let w = WeightFile::open(&p).unwrap();
    let r = regionWeight(1024);
    let all = |_: &str| true;
    let bad = Arena {
        kind: ArenaKind::Staging,
        capacity: 1024,
    };
    assert!(
        matches!(w.copy_to_arena(& bad, & r, 0, & all),
        Err(WeightError::ArenaKindMismatch { .. }))
    );
    assert!(
        matches!(w.copy_to_arena(& weights_arena(1024), & r, 600, & all),
        Err(WeightError::CapacityExceeded { .. }))
    );
    assert!(
        matches!(w.copy_to_arena(& weights_arena(1024), & r, u64::MAX - 1, & all),
        Err(WeightError::CapacityExceeded { .. }))
    );
    let mut first = [0u8; 1];
    r.read(0, &mut first).unwrap();
    assert_eq!(first[0], 0xEE);
    let none = |_: &str| false;
    let lw = w.copy_to_arena(&weights_arena(1024), &r, 7, &none).unwrap();
    assert!(lw.tensors.is_empty());
    assert_eq!(lw.end_offset, 7);
    std::fs::remove_file(&p).ok();
}
