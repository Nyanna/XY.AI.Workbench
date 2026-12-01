use crate::a::addr::Addr;
use crate::f::entry_address::EntryAddress;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::slot_bytes_address::SLOT_BYTESAddress;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::entry_at_address::entry_atAddress;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn entry_range_and_slot_at() {
    let e = entry_atAddress(1, 1000, 3);
    assert_eq!(e.range(), 1000..1000 + 3 * SLOT_BYTESAddress);
    assert_eq!(e.slot_at(999), None);
    assert_eq!(e.slot_at(1000), Some(SlotKernel(0)));
    assert_eq!(e.slot_at(1000 + SLOT_BYTESAddress - 1), Some(SlotKernel(0)));
    assert_eq!(e.slot_at(1000 + SLOT_BYTESAddress), Some(SlotKernel(1)));
    assert_eq!(e.slot_at(1000 + 3 * SLOT_BYTESAddress), None);
    assert_eq!(e.id(), SegmentId(1));
    assert_eq!(e.device_base(), Addr(1000));
}
