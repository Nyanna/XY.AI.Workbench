use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::entry_at_address::entry_atAddress;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn shared_bindings_across_epochs() {
    let mut m = AddressMap::new(0);
    let e = entry_atAddress(1, 0, 2);
    m.add(e.clone()).unwrap();
    let next = m.successor().unwrap();
    let r = EntryRef {
        entry: EntryId(7),
        section: 0,
    };
    e.assignment().bind(SlotKernel(0), r).unwrap();
    let seen = next.get(SegmentId(1)).unwrap().assignment().lookup(SlotKernel(0));
    assert_eq!(seen, Some(r));
    assert!(
        Arc::ptr_eq(m.get(SegmentId(1)).unwrap().states(), next.get(SegmentId(1))
        .unwrap().states())
    );
}
