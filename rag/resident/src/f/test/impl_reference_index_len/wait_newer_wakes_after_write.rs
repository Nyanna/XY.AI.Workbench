use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::payload_ref::PayloadRef;
use crate::d::reference_index::ReferenceIndex;
use crate::a::stamp::Stamp;
use crate::c::stamp_observer::StampObserver;
#[cfg(test)]
use crate::f::impl_reference_index_len::tests::index_fn::index;
#[cfg(test)]
use crate::f::impl_reference_index_len::tests::pr_reference::prReference;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[test]
fn wait_newer_wakes_after_write() {
    let ix = Arc::new(index());
    let mut obs = ix.subscribe();
    let w = ix.clone();
    let h = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        w.write(EntryId(1), prReference(&[], &[])).unwrap()
    });
    let got = obs.wait_newer(Some(Duration::from_secs(5)));
    assert_eq!(got, Some(h.join().unwrap()));
}
