use crate::d::event::Event;
use crate::b::event_error::EventError;
use crate::b::event_signal::EventSignal;
use std::clone::Clone;
use std::iter::Iterator;
use std::result::Result::Ok;
use std::string::ToString;
use std::thread;
use std::time::Duration;
use std::vec::Vec;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn cpu_event_signal_and_wait() {
    let (ev, sig) = Event::cpu();
    assert_eq!(ev.is_complete(), Ok(false));
    assert_eq!(ev.to_string(), "Event(cpu, pending)");
    let waiters: Vec<_> = (0..3)
        .map(|_| {
            let e = ev.clone();
            spawn(move || e.wait())
        })
        .collect();
    sleep(Duration::from_millis(20));
    sig.signal();
    sig.signal();
    for w in waiters {
        assert_eq!(w.join().unwrap(), Ok(()));
    }
    assert_eq!(ev.is_complete(), Ok(true));
    assert_eq!(ev.wait(), Ok(()));
    assert_eq!(ev.to_string(), "Event(cpu, complete)");
}
