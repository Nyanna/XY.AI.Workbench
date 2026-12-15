use crate::e::abort::Abort;
use crate::d::abort_cause::AbortCause;
use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::tests::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::e::state_eviction::StateEviction;
use crate::l::impl_eviction_run::a::step_eviction::StepEviction;
use crate::c::table_swap_error::TableSwapError;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;
use crate::d::tracked::Tracked;
use crate::a::lock::lock;
use crate::a::tier_eviction::TierEviction::Ram;
use crate::a::tier_eviction::TierEviction::Vram;
use crate::c::table_swap_error::TableSwapError::NoTable;
use crate::d::abort_cause::AbortCause::Table;

#[test]
fn abort_restore_prefers_newer_entry() {
    let fx = FxEviction::new();
    let old = fx.add(1, Ram, 100, 10.0, 0);
    let taken = lock(&fx.ev.state).entries.remove(&EvictKey(1)).unwrap();
    let newer = TrackSpec {
        tier: Vram,
        size: 7,
        ..old
    };
    fx.ev.track(EvictKey(1), newer, fx.at(5));
    let step = fx
        .ev
        .restore(EvictKey(1), taken, Table(NoTable));
    assert!(matches!(step, StepEviction::Aborted(_)));
    assert_eq!(fx.ev.bytes(TierEviction::Vram), 7);
    assert_eq!(fx.ev.bytes(TierEviction::Ram), 0);
}
