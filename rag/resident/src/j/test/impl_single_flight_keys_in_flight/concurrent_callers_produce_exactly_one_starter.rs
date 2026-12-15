use crate::i::flight_completer::FlightCompleter;
use crate::g::flight_load::FlightLoad;
use crate::a::flight_role::FlightRole;
use crate::j::impl_single_flight_keys_in_flight::tests::flights::Flights;
use crate::j::impl_single_flight_keys_in_flight::tests::no_clone::NoClone;
use crate::i::single_flight::SingleFlight;
use crate::j::impl_single_flight_keys_in_flight::tests::slot_load::SlotLoad;
use crate::a::task_error::TaskError;
use crate::j::impl_single_flight_keys_in_flight::tests::key::key;
use futures::executor::block_on;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Barrier;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::a::flight_role::FlightRole::Starter;
use std::sync::atomic::Ordering::SeqCst;
use std::thread::scope;

#[test]
fn concurrent_callers_produce_exactly_one_starter() {
    const THREADS: usize = 16;
    let sf = Flights::new();
    let slot: SlotLoad = Mutex::new(None);
    let starts = AtomicUsize::new(0);
    let barrier = Barrier::new(THREADS);
    let flights: Vec<FlightLoad<u32, NoClone>> = scope(|s| {
        let handles: Vec<_> = (0..THREADS)
            .map(|_| {
                s.spawn(|| {
                    barrier.wait();
                    sf.join_or_start(
                        key(),
                        |c| {
                            starts.fetch_add(1, SeqCst);
                            *slot.lock().unwrap() = Some(c);
                        },
                    )
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    assert_eq!(starts.load(Ordering::SeqCst), 1);
    let starters = flights.iter().filter(|f| f.role() == Starter).count();
    assert_eq!(starters, 1);
    slot.lock().unwrap().take().unwrap().finish(Ok(9));
    for f in &flights {
        assert_eq!(block_on(f.wait()), Ok(& 9));
    }
    assert_eq!(sf.in_flight(), 0);
}
