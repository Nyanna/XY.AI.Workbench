use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_load::FlightLoad;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::flights::Flights;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
use crate::i::single_flight::SingleFlight;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::slot_load::SlotLoad;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::key::key;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::park::park;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Mutex;

#[test]
fn entry_is_removed_before_waiters_see_the_result() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let a = sf.join_or_start(key(), park(&slot));
    slot.lock().unwrap().take().unwrap().finish(Ok(1));
    assert_eq!(sf.in_flight(), 0);
    assert!(! sf.is_in_flight(& key()));
    assert!(a.task().result().is_some());
}
