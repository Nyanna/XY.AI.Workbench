use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::f::inner_index::InnerIndex;
use crate::a::owned_payload::OwnedPayload;
use crate::b::payload_index::PayloadIndex;
use std::convert::Into;
use std::iter::Iterator;
use std::vec::Vec;

impl InnerIndex {
    pub(crate) fn read_all(index: &dyn Index, ids: &[EntryId]) -> Vec<OwnedPayload> {
        ids.iter().map(|&id| index.read(id).into()).collect()
    }
}
