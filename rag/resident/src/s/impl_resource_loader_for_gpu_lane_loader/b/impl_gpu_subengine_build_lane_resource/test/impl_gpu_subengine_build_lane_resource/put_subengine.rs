use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::index_rig_index::IndexRigIndex;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn putSubengine(rig: &IndexRigIndex, ids: &[u64]) {
    for id in ids {
        let vector: Vec<u8> = (0..8)
            .flat_map(|i| (*id as f32 + i as f32).to_le_bytes())
            .collect();
        rig.index
            .write(
                EntryId(*id),
                PayloadRef {
                    vector: &vector,
                    meta: b"meta",
                },
            )
            .unwrap();
    }
}
