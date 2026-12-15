use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_load::FlightLoad;
use crate::j::impl_single_flight_keys_in_flight::tests::flights::Flights;
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
use crate::h::shared_load_aggregation::SharedLoadAggregation;
use crate::i::single_flight::SingleFlight;
use crate::j::impl_single_flight_keys_in_flight::tests::slot_load::SlotLoad;
use crate::j::impl_single_flight_keys_in_flight::tests::key::key;
use crate::j::impl_single_flight_keys_in_flight::tests::park::park;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Mutex;

#[test]
fn stale_id_does_not_remove_a_newer_entry() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let _a = sf.join_or_start(key(), park(&slot));
    sf.shared.remove_if_current(&key(), 9_999);
    assert!(sf.is_in_flight(& key()));
    slot.lock().unwrap().take().unwrap().finish(Ok(1));
    assert!(! sf.is_in_flight(& key()));
}
