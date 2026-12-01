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
use std::clone::Clone;
use std::option::Option::None;
use std::result::Result::Ok;
use std::sync::Mutex;

#[test]
fn all_handles_share_the_result() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let a = sf.join_or_start(key(), park(&slot));
    let b = sf.join_or_start(key(), |_| unreachable!());
    let c = b.clone();
    slot.lock().unwrap().take().unwrap().finish(Ok(7));
    assert_eq!(block_on(a.wait()), Ok(& 7));
    assert_eq!(block_on(b.wait()), Ok(& 7));
    assert_eq!(block_on(c.wait()), Ok(& 7));
    assert_eq!(c.role(), FlightRole::Joiner);
    assert!(std::ptr::eq(block_on(a.wait()).unwrap(), block_on(b.wait()).unwrap()));
}
