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
#[cfg(test)]
use crate::j::impl_single_flight_keys_in_flight::tests::park::park;
use futures::executor::block_on;
use std::convert::Into;
use std::option::Option::None;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Mutex;

#[test]
fn new_caller_after_finish_starts_a_new_flight_without_caching() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let first = sf.join_or_start(key(), park(&slot));
    slot.lock().unwrap().take().unwrap().finish(Err(NoClone("x".into())));
    let second = sf.join_or_start(key(), park(&slot));
    assert_eq!(second.role(), FlightRole::Starter);
    assert!(second.task().result().is_none());
    slot.lock().unwrap().take().unwrap().finish(Ok(2));
    assert_eq!(block_on(second.wait()), Ok(& 2));
    assert!(matches!(block_on(first.wait()), Err(TaskError::Failed(_))));
}
