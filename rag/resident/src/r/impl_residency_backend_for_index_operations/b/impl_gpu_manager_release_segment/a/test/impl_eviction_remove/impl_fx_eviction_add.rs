use crate::a::evict_key::EvictKey;
use crate::i::eviction::Eviction;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::a::tier_eviction::TierEviction;
use crate::c::track_spec::TrackSpec;

impl FxEviction {
    pub(crate) fn add(&self, id: u64, tier: TierEviction, size: u64, cost: f64, secs: u64) -> TrackSpec {
        let spec = self.spec(id, tier, size, cost);
        self.ev.track(EvictKey(id), spec, self.at(secs));
        spec
    }
}
