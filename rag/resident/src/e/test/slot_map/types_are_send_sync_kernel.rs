use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::b::kernel_hit::KernelHit;
use crate::e::slot_map::SlotMap;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_syncKernel() {
    fn check<T: Send + Sync>() {}
    check::<AddrLayout>();
    check::<SlotMap>();
    check::<KernelHit>();
    check::<AddrLayoutError>();
}
