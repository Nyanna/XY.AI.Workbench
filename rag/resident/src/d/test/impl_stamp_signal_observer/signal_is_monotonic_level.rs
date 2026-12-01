use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::b::stamp_signal::StampSignal;
use std::option::Option::None;
use std::option::Option::Some;
use std::time::Duration;

#[test]
fn signal_is_monotonic_level() {
    let sig = StampSignal::new(Stamp(0));
    sig.publish(Stamp(5));
    sig.publish(Stamp(3));
    assert_eq!(sig.current(), Stamp(5));
    let mut obs = sig.observer();
    assert_eq!(obs.wait_newer(Some(Duration::from_millis(10))), None);
    sig.publish(Stamp(6));
    sig.publish(Stamp(7));
    assert_eq!(obs.wait_newer(None), Some(Stamp(7)));
    assert_eq!(obs.wait_newer(Some(Duration::from_millis(10))), None);
}
