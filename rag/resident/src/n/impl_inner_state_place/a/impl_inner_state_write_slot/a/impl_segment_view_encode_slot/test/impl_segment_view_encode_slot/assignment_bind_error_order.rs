use crate::a::addr::Addr;
use crate::b::entry_ref::EntryRef;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::eref_slot::erefSlot;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;
use std::result::Result::Err;

#[test]
fn assignment_bind_error_order() {
    let v = viewSlot(2, 1024);
    let a = SlotAssignment::fixed(&v, Addr(0)).unwrap();
    a.bind(SlotKernel(0), erefSlot(1, 0)).unwrap();
    assert_eq!(
        a.bind(SlotKernel(2), erefSlot(1, 0)), Err(SlotError::SlotOutOfRange { slot : 2, count : 2
        })
    );
    assert_eq!(
        a.bind(SlotKernel(0), erefSlot(1, 0)), Err(SlotError::SlotOccupied { slot : 0, entry :
        erefSlot(1, 0) })
    );
    assert_eq!(
        a.bind(SlotKernel(0), erefSlot(2, 0)), Err(SlotError::SlotOccupied { slot : 0, entry :
        erefSlot(1, 0) })
    );
    assert_eq!(
        a.bind(SlotKernel(1), erefSlot(1, 0)), Err(SlotError::EntryAlreadyBound { entry : erefSlot(1,
                                                                                                   0), slot : 0 })
    );
    assert_eq!(
        a.unbind(SlotKernel(2)), Err(SlotError::SlotOutOfRange { slot : 2, count : 2 })
    );
    assert_eq!(
        a.byte_range(SlotKernel(2)), Err(SlotError::SlotOutOfRange { slot : 2, count : 2 })
    );
    assert_eq!(
        a.device_addr(SlotKernel(2)), Err(SlotError::SlotOutOfRange { slot : 2, count : 2 })
    );
}
