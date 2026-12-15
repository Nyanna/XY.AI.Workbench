use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_load::FlightLoad;
use crate::j::impl_single_flight_keys_in_flight::tests::flights::Flights;
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
use crate::i::single_flight::SingleFlight;
use crate::j::impl_single_flight_keys_in_flight::tests::slot_load::SlotLoad;
use crate::a::task_error::TaskError;
use crate::j::impl_single_flight_keys_in_flight::tests::key::key;
use crate::j::impl_single_flight_keys_in_flight::tests::park::park;
use futures::executor::block_on;
use std::convert::Into;
use std::option::Option::None;
use std::result::Result::Err;
use std::sync::Mutex;
use crate::a::task_error::TaskError::Failed;

#[test]
fn failure_is_shared_without_cloning() {
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let a = sf.join_or_start(key(), park(&slot));
    let b = sf.join_or_start(key(), |_| unreachable!());
    slot.lock().unwrap().take().unwrap().finish(Err(NoClone("boom".into())));
    let expected = NoClone("boom".into());
    assert_eq!(block_on(a.wait()), Err(TaskError::Failed(& expected)));
    assert_eq!(block_on(b.wait()), Err(TaskError::Failed(& expected)));
    let (ea, eb) = match (block_on(a.wait()), block_on(b.wait())) {
        (Err(Failed(x)), Err(Failed(y))) => (x, y),
        _ => unreachable!(),
    };
    assert!(std::ptr::eq(ea, eb));
}
