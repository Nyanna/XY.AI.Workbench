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
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Mutex;
use std::time::Duration;

#[test]
fn waiter_blocked_before_finish_is_woken() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let a = sf.join_or_start(key(), park(&slot));
    let b = sf.join_or_start(key(), |_| unreachable!());
    std::thread::scope(|s| {
        let waiter = s.spawn(|| block_on(b.wait()).map(|v| *v).map_err(|_| ()));
        std::thread::sleep(Duration::from_millis(50));
        slot.lock().unwrap().take().unwrap().finish(Ok(42));
        assert_eq!(waiter.join().unwrap(), Ok(42));
    });
    assert_eq!(block_on(a.wait()), Ok(& 42));
}
