use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::e::state_eviction::StateEviction;
use crate::c::track_spec::TrackSpec;
use crate::a::lock::lock;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::victims::victims;
use crate::a::tier_eviction::TierEviction::Ram;
use std::thread::scope;

#[test]
fn poisoned_locks_are_taken_overEviction() {
    let fx = FxEviction::new();
    fx.add(1, Ram, 10, 1.0, 0);
    scope(|s| {
        let state = s
            .spawn(|| {
                let _guard = lock(&fx.ev.state);
                panic!("poison state");
            });
        assert!(state.join().is_err());
        let serial = s
            .spawn(|| {
                let _guard = lock(&fx.ev.evict_lock);
                panic!("poison serial");
            });
        assert!(serial.join().is_err());
    });
    assert!(fx.ev.state.is_poisoned());
    assert!(fx.ev.evict_lock.is_poisoned());
    assert_eq!(fx.ev.len(), 1);
    assert!(fx.ev.touch(EvictKey(1), fx.at(1)));
    let out = fx.ev.tick(fx.at(1000));
    assert_eq!(victims(& out), vec![1]);
    assert_eq!(fx.reclaim_all(), 1);
}
