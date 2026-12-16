use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::populate_mixed::populate_mixed;
use crate::a::tier_eviction::TierEviction::Vram;
use std::time::Instant;

#[test]
fn identical_state_gives_identical_decisions() {
    let origin = Instant::now();
    let a = FxEviction::with_origin(origin);
    let b = FxEviction::with_origin(origin);
    populate_mixed(&a);
    populate_mixed(&b);
    let out_a = a.ev.tick(a.at(5));
    let out_b = b.ev.tick(b.at(5));
    assert!(! out_a.decisions.is_empty());
    assert_eq!(out_a, out_b);
    let room_a = a.ev.make_room(Vram, 200);
    let room_b = b.ev.make_room(Vram, 200);
    assert!(room_a.as_ref().is_ok_and(| o | ! o.decisions.is_empty()));
    assert_eq!(room_a, room_b);
}
