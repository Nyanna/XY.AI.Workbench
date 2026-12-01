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
use std::result::Result::Ok;
use std::sync::Mutex;

#[test]
fn dropping_a_wait_future_does_not_affect_the_flight() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let a = sf.join_or_start(key(), park(&slot));
    {
        let fut = a.wait();
        drop(fut);
    }
    assert!(sf.is_in_flight(& key()));
    slot.lock().unwrap().take().unwrap().finish(Ok(5));
    assert_eq!(block_on(a.wait()), Ok(& 5));
}
