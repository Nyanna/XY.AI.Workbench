use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::b::pin_pin::PinPin;
use crate::a::tier_budget::TierBudget;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use std::mem::drop;
use std::result::Result::Err;

#[test]
fn pin_survives_touch_and_blocks_all_eviction_paths() {
    let fx = FxEviction::new();
    fx.ev.set_budget(Ram, TierBudget::new(100, 0, 0));
    fx.add(1, Ram, 100, 1.0, 0);
    let pin = fx.ev.pin(EvictKey(1)).unwrap();
    fx.ev.touch(EvictKey(1), fx.at(1));
    assert!(fx.ev.is_pinned(EvictKey(1)));
    assert!(fx.ev.evict_idle(TierEviction::Ram, fx.at(100_000)).decisions.is_empty());
    assert!(fx.ev.relieve_pressure(TierEviction::Ram).decisions.is_empty());
    assert!(fx.ev.tick(fx.at(100_000)).decisions.is_empty());
    assert_eq!(
        fx.ev.make_room(TierEviction::Ram, 50), Err(EvictionError::Exhausted { requested : 50,
        available : 0 })
    );
    assert!(fx.ev.contains(EvictKey(1)));
    drop(pin);
    let out = fx.ev.evict_idle(Ram, fx.at(100_000));
    assert_eq!(victims(& out), vec![1]);
}
