use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_load::FlightLoad;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::flights::Flights;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
use crate::i::single_flight::SingleFlight;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::slot_load::SlotLoad;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::key::key;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::park::park;
use futures::executor::block_on;
use std::mem::drop;
use std::option::Option::None;
use std::result::Result::Err;
use std::sync::Mutex;

#[test]
fn dropping_a_parked_completer_cancels_joiners() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let _a = sf.join_or_start(key(), park(&slot));
    let b = sf.join_or_start(key(), |_| unreachable!());
    drop(slot.lock().unwrap().take());
    assert_eq!(block_on(b.wait()), Err(TaskError::Cancelled));
    assert_eq!(sf.in_flight(), 0);
}
