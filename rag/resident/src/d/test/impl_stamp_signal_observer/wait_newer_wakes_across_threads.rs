use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::d::impl_stamp_signal_observer::tests::mem_index_index::MemIndexIndex;
use crate::a::payload_ref::PayloadRef;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
use crate::d::impl_stamp_signal_observer::tests::pr_index::prIndex;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn wait_newer_wakes_across_threads() {
    let idx = Arc::new(MemIndexIndex::new());
    let mut obs = idx.subscribe();
    let writer = {
        let idx = Arc::clone(&idx);
        spawn(move || {
            sleep(Duration::from_millis(20));
            idx.write(EntryId(1), prIndex(&[0; 4], b"")).unwrap()
        })
    };
    let got = obs.wait_newer(Some(Duration::from_secs(5)));
    assert_eq!(got, Some(writer.join().unwrap()));
}
