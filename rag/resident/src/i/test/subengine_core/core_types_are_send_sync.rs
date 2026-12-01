use crate::h::queue_registrations::QueueRegistrations;
use crate::i::subengine_core::SubengineCore;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn core_types_are_send_sync() {
    fn check<T: Send + Sync>() {}
    check::<SubengineCore>();
    check::<QueueRegistrations>();
}
