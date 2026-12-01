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
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::key::key;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::park::park;
use std::clone::Clone;
use std::default::Default;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Mutex;

#[test]
fn clones_of_single_flight_share_state() {
    let sf = Flights::default();
    let other = sf.clone();
    let slot: SlotLoad = Mutex::new(None);
    let _a = sf.join_or_start(key(), park(&slot));
    let b = other.join_or_start(key(), |_| unreachable!());
    assert_eq!(b.role(), FlightRole::Joiner);
    assert_eq!(other.in_flight(), 1);
    slot.lock().unwrap().take().unwrap().finish(Ok(1));
}
