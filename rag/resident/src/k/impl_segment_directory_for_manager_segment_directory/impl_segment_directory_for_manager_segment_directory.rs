use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::i::manager_segment_directory::ManagerSegmentDirectory;
use crate::h::mapping_store::MappingStore;
use crate::f::segment_binding::SegmentBinding;
use crate::g::segment_directory::SegmentDirectory;
use crate::a::segment_id::SegmentId;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_states::SlotStates;
use std::clone::Clone;
use std::option::Option::Some;
use std::option::Option;
use std::sync::Arc;

impl SegmentDirectory for ManagerSegmentDirectory {
    fn binding(&self, id: SegmentId) -> Option<SegmentBinding> {
        let map = self.store.current();
        let entry = map.get(id)?;
        Some(SegmentBinding {
            assignment: Arc::clone(entry.assignment()),
            states: Arc::clone(entry.states()),
        })
    }
}
