#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::recording_observer::RecordingObserver;
use std::clone::Clone;
use std::ops::Deref;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

#[test]
fn cycle_span_closes_when_closure_panics() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let m = IndexManager::with_observer(
        IndexId::new("idx"),
        Arc::new(RecordingObserver(Arc::clone(&events))),
    );
    m.attach(FakeIndexManager::arc(1));
    let result = catch_unwind(
        AssertUnwindSafe(|| {
            let _ = m.run_cycle("boom", |_| -> () { panic!("cycle failure") });
        }),
    );
    assert!(result.is_err());
    assert_eq!(* events.lock().unwrap(), vec!["enter idx boom", "exit idx boom"]);
}
