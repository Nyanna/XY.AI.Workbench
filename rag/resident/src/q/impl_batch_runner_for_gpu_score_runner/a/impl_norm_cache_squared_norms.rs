use std::mem::take;
use crate::a::d_type_d::DTypeD;
use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::norm_cache::NormCache;
use crate::b::payload_index::PayloadIndex;
use crate::a::resident_error::ResidentError;
use crate::b::ring_entry::RingEntry;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use crate::b::decode_vector::decode_vector;
use crate::a::dot_cpu::dotCpu;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::vec::Vec;

impl NormCache {
    /// Squared norm of the vector behind each ring entry, in ring order. A norm is taken from the
    /// RAM index when no cached one matches the stamp of the slot; the cache then holds exactly
    /// the entries of `ring`.
    pub(crate) fn squared_norms(
        &self,
        index: &dyn Index,
        dtype: DTypeD,
        ring: &[RingEntry],
    ) -> Result<Vec<f32>, String> {
        let mut known = take(&mut *lock(&self.norms));
        let mut kept = HashMap::with_capacity(ring.len());
        let mut norms = Vec::with_capacity(ring.len());
        for item in ring {
            let cached = known
                .remove(&item.entry)
                .filter(|(stamp, _)| *stamp == item.resident);
            let norm = match cached {
                Some((stamp, norm)) => {
                    kept.insert(item.entry, (stamp, norm));
                    norm
                }
                None => {
                    let payload = index.read(item.entry);
                    let vector = decode_vector(dtype, &payload.vector)
                        .map_err(|e| format!("entry {}: {e}", item.entry.0))?;
                    let norm = dotCpu(&vector, &vector);
                    if !item.stale && index.stamp(item.entry) == Some(item.resident) {
                        kept.insert(item.entry, (item.resident, norm));
                    }
                    norm
                }
            };
            norms.push(norm);
        }
        *lock(&self.norms) = kept;
        Ok(norms)
    }
}
