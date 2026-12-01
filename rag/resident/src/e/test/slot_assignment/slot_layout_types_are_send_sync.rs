use crate::b::descriptor::Descriptor;
use crate::b::entry_ref::EntryRef;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_meta::SlotMeta;
use crate::a::slot_states::SlotStates;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn slot_layout_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<SegmentView>();
    check::<Descriptor>();
    check::<SlotClass>();
    check::<EntryRef>();
    check::<SlotMeta>();
    check::<SlotStates>();
    check::<SlotAssignment>();
    check::<SlotError>();
}
