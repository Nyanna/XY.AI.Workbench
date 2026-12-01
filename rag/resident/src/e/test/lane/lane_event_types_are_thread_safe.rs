use crate::d::event::Event;
use crate::b::event_signal::EventSignal;
use crate::e::lane::Lane;
use crate::c::mock_event_control::MockEventControl;
use std::clone::Clone;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn lane_event_types_are_thread_safe() {
    fn check<T: Send + Sync>() {}
    fn check_clone<T: Send + Sync + Clone>() {}
    check::<Event>();
    check_clone::<EventSignal>();
    check_clone::<MockEventControl>();
    check::<Lane>();
}
