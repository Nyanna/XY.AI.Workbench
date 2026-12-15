use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::default::Default;
use std::result::Result::Ok;

#[test]
fn make_room_with_need_zero_on_full_tier_is_noop() {
    let fx = FxEviction::new();
    fx.ev.set_budget(Ram, TierBudget::new(100, 0, 0));
    fx.add(1, Ram, 100, 1.0, 0);
    assert_eq!(fx.ev.make_room(TierEviction::Ram, 0), Ok(EvictionOutcome::default()));
    assert!(fx.ev.contains(EvictKey(1)));
}
