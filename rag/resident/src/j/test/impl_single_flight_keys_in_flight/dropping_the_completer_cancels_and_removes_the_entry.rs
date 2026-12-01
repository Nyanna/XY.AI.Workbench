use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_load::FlightLoad;
use crate::a::flight_role::FlightRole;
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
use std::result::Result::Ok;
use std::sync::Mutex;

#[test]
fn dropping_the_completer_cancels_and_removes_the_entry() {
    let sf = Flights::new();
    let a = sf.join_or_start(key(), |c| drop(c));
    let slot: SlotLoad = Mutex::new(None);
    assert_eq!(sf.in_flight(), 0);
    assert_eq!(block_on(a.wait()), Err(TaskError::Cancelled));
    let b = sf.join_or_start(key(), park(&slot));
    assert_eq!(b.role(), FlightRole::Starter);
    slot.lock().unwrap().take().unwrap().finish(Ok(3));
    assert_eq!(block_on(b.wait()), Ok(& 3));
}
