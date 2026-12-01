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
use crate::f::task::Task;
use crate::a::task_error::TaskError;
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::key::key;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

#[test]
fn starter_calls_start_once_and_joiner_never() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let starts = AtomicUsize::new(0);
    let a = sf
        .join_or_start(
            key(),
            |c| {
                starts.fetch_add(1, Ordering::SeqCst);
                *slot.lock().unwrap() = Some(c);
            },
        );
    let b = sf
        .join_or_start(
            key(),
            |_| {
                starts.fetch_add(1, Ordering::SeqCst);
            },
        );
    assert_eq!(a.role(), FlightRole::Starter);
    assert_eq!(b.role(), FlightRole::Joiner);
    assert_eq!(starts.load(Ordering::SeqCst), 1);
    assert_eq!(sf.in_flight(), 1);
    assert!(sf.is_in_flight(& key()));
    assert_eq!(sf.keys_in_flight(), vec![key()]);
    assert!(a.task().result().is_none());
    slot.lock().unwrap().take().unwrap().finish(Ok(7));
}
