use crate::e::abort::Abort;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::b::eviction_decision::EvictionDecision;
use crate::a::eviction_error::EvictionError;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::b::pin::PinPin;
use crate::b::region_handle::RegionHandle;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use std::iter::Iterator;
use std::mem::drop;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::scope;
use std::thread::yield_now;

#[test]
fn concurrent_use_keeps_table_map_and_tracking_consistent() {
    const N: u64 = 40;
    let fx = FxEviction::new();
    let mut specs = Vec::new();
    for id in 0..N {
        let tier = if id % 2 == 0 { Vram } else { Ram };
        specs.push(fx.add(id, tier, 10, 1.0 + (id % 5) as f64, 0));
    }
    let done = AtomicBool::new(false);
    let far = fx.at(100_000);
    let (decided, mut reclaimed) = scope(|s| {
        let mut workers = Vec::new();
        for w in 0..4u64 {
            let fx = &fx;
            workers
                .push(
                    s
                        .spawn(move || {
                            for round in 0..200u64 {
                                let key = EvictKey((w * 7 + round) % N);
                                fx.ev.touch(key, fx.at(0));
                                if let Some(pin) = fx.ev.pin(key) {
                                    for _ in 0..20 {
                                        assert!(fx.ev.contains(key));
                                    }
                                    drop(pin);
                                }
                                fx.ev.occupancy(Ram);
                                fx.ev.len_tier(Vram);
                            }
                        }),
                );
        }
        let evictor = s
            .spawn(|| {
                let mut decided = 0usize;
                let mut reclaimed = 0usize;
                while !done.load(SeqCst) {
                    let out = fx.ev.tick(far);
                    assert!(out.aborted.is_none());
                    decided += out.decisions.len();
                    if let Ok(room) = fx.ev.make_room(Ram, 5) {
                        assert!(room.aborted.is_none());
                        decided += room.decisions.len();
                    }
                    reclaimed += fx.reclaim_all();
                    yield_now();
                }
                (decided, reclaimed)
            });
        for w in workers {
            w.join().unwrap();
        }
        done.store(true, SeqCst);
        evictor.join().unwrap()
    });
    reclaimed += fx.reclaim_all();
    assert_eq!(decided + fx.ev.len(), N as usize);
    assert_eq!(reclaimed, decided);
    for (id, spec) in specs.iter().enumerate() {
        let tracked = fx.ev.contains(EvictKey(id as u64));
        assert_eq!(fx.in_table(& spec.region), tracked, "table {id}");
        assert_eq!(fx.in_map(id as u64), tracked, "map {id}");
        assert_eq!(fx.is_live(& spec.region), tracked, "region {id}");
    }
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Vram), 0);
    assert_eq!(fx.ev.deferred_bytes(TierEviction::Ram), 0);
}
