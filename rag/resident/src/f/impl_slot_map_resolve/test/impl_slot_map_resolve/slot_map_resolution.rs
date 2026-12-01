use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::entry_id::EntryId;
use crate::b::kernel_hit::KernelHit;
use crate::a::slot_kernel::SlotKernel;
use crate::e::slot_map::SlotMap;
use crate::e::choose_layout::choose_layout;
#[cfg(test)]
use crate::f::impl_slot_map_resolve::impl_slot_map_resolve::tests::eid_kernel::eidKernel;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn slot_map_resolution() {
    let l = choose_layout(0, &[4, 8, 2], 0).unwrap();
    assert_eq!(
        l.clone().into_slot_map(vec![eidKernel(1)]), Err(AddrLayoutError::CountMismatch {
        expected : 3, got : 1 })
    );
    let m = l.into_slot_map(vec![eidKernel(10), eidKernel(20), eidKernel(30)]).unwrap();
    assert_eq!(m.layout().len(), 3);
    assert_eq!(m.entry_of(Addr(3)), Some(eidKernel(10)));
    assert_eq!(m.entry_of(Addr(4)), Some(eidKernel(20)));
    assert_eq!(m.entry_of(Addr(11)), Some(eidKernel(20)));
    assert_eq!(m.entry_of(Addr(12)), Some(eidKernel(30)));
    assert_eq!(m.entry_of(Addr(14)), None);
    assert_eq!(m.entry_of_slot(SlotKernel(3)), None);
    let hit = KernelHit {
        addr: Addr(13),
        score: 0.5,
    };
    assert_eq!(m.resolve(hit), Some((eidKernel(30), 0.5)));
    assert_eq!(m.resolve(KernelHit { addr : Addr(99), score : 1.0 }), None);
}
