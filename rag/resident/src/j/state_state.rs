use crate::a::entry_id::EntryId;
use crate::i::manifest::Manifest;
use crate::g::record_record::RecordRecord;
use crate::b::region_handle::RegionHandle;
use crate::b::slot_ref::SlotRef;
use crate::g::unpublished::Unpublished;
use std::collections::HashMap;
use std::collections::HashSet;
use std::default::Default;
use std::option::Option;
use std::sync::Arc;
use std::vec::Vec;

#[derive(Default)]
pub(crate) struct StateState {
    /// Ascending by segment ID.
    pub(crate) records: Vec<RecordRecord>,
    pub(crate) unpublished: Vec<Unpublished>,
    /// Entries placed in an unpublished segment.
    pub(crate) in_flight: HashSet<EntryId>,
    /// Slots to hide in the next gap.
    pub(crate) retired_slots: Vec<(SlotRef, EntryId)>,
    pub(crate) next_id: u64,
    pub(crate) next_first_slot: u64,
    /// First slots of reported segments that are not published yet.
    pub(crate) first_slots: HashMap<RegionHandle, u32>,
    /// RAM table version; grows with every change of the published records.
    pub(crate) table_version: u64,
    pub(crate) previous_manifest: Option<Arc<Manifest>>,
}
