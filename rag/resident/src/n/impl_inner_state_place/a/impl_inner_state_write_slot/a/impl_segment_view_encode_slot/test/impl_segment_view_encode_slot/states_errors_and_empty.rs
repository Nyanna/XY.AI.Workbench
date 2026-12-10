use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_meta::SlotMeta;
use crate::a::slot_states::SlotStates;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;
use std::result::Result::Err;

#[test]
fn states_errors_and_empty() {
    let v = viewSlot(2, 2048);
    let s = SlotStates::new(&v);
    assert_eq!(
        s.set_filled(SlotKernel(2), 1), Err(SlotError::SlotOutOfRange { slot : 2, count : 2 })
    );
    assert_eq!(
        s.set_filled(SlotKernel(5), 99), Err(SlotError::SlotOutOfRange { slot : 5, count : 2
        })
    );
    assert_eq!(
        s.set_filled(SlotKernel(0), 33), Err(SlotError::TokensExceedClass { tokens : 33, max :
        32 })
    );
    assert!(! s.is_valid(SlotKernel(0)));
    assert!(s.set_filled(SlotKernel(0), 32).is_ok());
    assert_eq!(
        s.invalidate(SlotKernel(2)), Err(SlotError::SlotOutOfRange { slot : 2, count : 2 })
    );
    assert_eq!(s.meta(SlotKernel(2)), Err(SlotError::SlotOutOfRange { slot : 2, count : 2 }));
    let empty = SlotStates::new(&viewSlot(0, 0));
    assert!(empty.snapshot_words().is_empty());
    assert_eq!(empty.valid_count(), 0);
}
