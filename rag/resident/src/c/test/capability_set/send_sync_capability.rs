use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn send_syncCapability() {
    fn check<T: Send + Sync>() {}
    check::<Name>();
    check::<CapabilitySet>();
}
