use crate::a::addr::Addr;
use crate::a::entry_id::EntryId;
use crate::a::evict_key::EvictKey;
use crate::b::eviction_decision::EvictionDecision;
use crate::f::eviction_outcome::EvictionOutcome;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::g::record_record::RecordRecord;
use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;
use crate::c::segment_view::SegmentView;
use crate::j::state_state::StateState;
use crate::a::lock::lock;
use log::error;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Err;

impl InnerState {
    /// Cleans up the evicted segments of this manager and republishes the manifest.
    pub(crate) fn after_eviction(&self, outcome: &EvictionOutcome) {
        let mut evicted = 0;
        for decision in &outcome.decisions {
            let id = SegmentId(decision.victim.0);
            let known = lock(&self.state).records.iter().any(|r| r.id == id);
            if known {
                self.cleanup_segment(id);
                evicted += 1;
            }
        }
        if evicted == 0 {
            return;
        }
        let result = self
            .manifest_specs(&[], None)
            .and_then(|specs| self.publish_manifest(&specs));
        if let Err(e) = result {
            log::error!("gpu_manager: manifest after eviction not published: {e}");
        }
    }
}
