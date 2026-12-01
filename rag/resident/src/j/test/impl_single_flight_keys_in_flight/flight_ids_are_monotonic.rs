use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_load::FlightLoad;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::flights::Flights;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
use crate::i::single_flight::SingleFlight;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::slot_load::SlotLoad;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::key::key;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::park::park;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Mutex;

#[test]
fn flight_ids_are_monotonic() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let mut last = None;
    for _ in 0..3 {
        let _f = sf.join_or_start(key(), park(&slot));
        let id = slot.lock().unwrap().as_ref().unwrap().id;
        if let Some(prev) = last {
            assert!(id > prev);
        }
        last = Some(id);
        slot.lock().unwrap().take().unwrap().finish(Ok(0));
    }
}
