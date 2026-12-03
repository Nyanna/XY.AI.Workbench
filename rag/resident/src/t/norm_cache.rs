use crate::a::d_type::DType;
use crate::a::dot_cpu::dotCpu;
use crate::a::entry_id::EntryId;
use crate::a::lock::lock;
use crate::a::stamp::Stamp;
use crate::d::index::Index;
use crate::t::decode_vector::decode_vector;
use crate::t::resident_ring::RingEntry;
use std::collections::HashMap;
use std::sync::Mutex;

/// Squared norms of the documents of a mirror, by the stamp of the vector they were taken from.
/// The GPU kernel yields dot products only; cosine and euclidean scores need the norms.
#[derive(Default)]
pub(crate) struct NormCache {
    norms: Mutex<HashMap<EntryId, (Stamp, f32)>>,
}

impl NormCache {
    /// Squared norm of the vector behind each ring entry, in ring order. A norm is taken from the
    /// RAM index when no cached one matches the stamp of the slot; the cache then holds exactly
    /// the entries of `ring`.
    pub(crate) fn squared_norms(
        &self,
        index: &dyn Index,
        dtype: DType,
        ring: &[RingEntry],
    ) -> Result<Vec<f32>, String> {
        let mut known = std::mem::take(&mut *lock(&self.norms));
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
