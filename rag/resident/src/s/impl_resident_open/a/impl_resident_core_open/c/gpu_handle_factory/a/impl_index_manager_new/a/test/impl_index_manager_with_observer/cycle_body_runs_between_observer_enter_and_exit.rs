#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::recording_observer::RecordingObserver;
use std::clone::Clone;
use std::ops::Deref;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

#[test]
fn cycle_body_runs_between_observer_enter_and_exit() {
    let events = Arc::new(Mutex::new(Vec::new()));
    let m = IndexManager::with_observer(
        IndexId::new("idx"),
        Arc::new(RecordingObserver(Arc::clone(&events))),
    );
    m.attach(FakeIndexManager::arc(1));
    m.run_cycle("sweep", |_| events.lock().unwrap().push("body".to_string())).unwrap();
    events.lock().unwrap().push("after".to_string());
    assert_eq!(
        * events.lock().unwrap(), vec!["enter idx sweep", "body", "exit idx sweep",
        "after"]
    );
}
