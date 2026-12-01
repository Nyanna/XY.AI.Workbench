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
use std::option::Option::None;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Ok;
use std::sync::Mutex;

#[test]
fn panic_in_start_propagates_and_cancels() {
    let sf = Flights::new();
    let outcome = catch_unwind(
        AssertUnwindSafe(|| {
            sf.join_or_start(
                key(),
                |c| {
                    let _c = c;
                    panic!("start failed");
                },
            )
        }),
    );
    assert!(outcome.is_err());
    assert_eq!(sf.in_flight(), 0);
    let slot: SlotLoad = Mutex::new(None);
    let again = sf.join_or_start(key(), park(&slot));
    assert_eq!(again.role(), FlightRole::Starter);
    slot.lock().unwrap().take().unwrap().finish(Ok(1));
}
