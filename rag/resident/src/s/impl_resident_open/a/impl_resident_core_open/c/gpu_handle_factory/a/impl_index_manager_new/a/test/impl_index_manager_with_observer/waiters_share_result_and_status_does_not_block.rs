use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::h::impl_index_manager_status::a::manager_status::ManagerStatus;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::manager_manager::managerManager;
use std::clone::Clone;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use std::sync::mpsc::channel;
use std::thread::sleep;
use std::thread::spawn;

#[test]
fn waiters_share_result_and_status_does_not_block() {
    let m = Arc::new(managerManager());
    m.attach(FakeIndexManager::arc(4));
    let (started_tx, started_rx) = channel();
    let (release_tx, release_rx) = channel::<()>();
    let init_m = Arc::clone(&m);
    let initializer = spawn(move || {
        init_m
            .activate(|_| {
                started_tx.send(()).unwrap();
                release_rx.recv().unwrap();
                Err("late failure".to_string())
            })
    });
    started_rx.recv().unwrap();
    let waiter_m = Arc::clone(&m);
    let waiter = spawn(move || {
        waiter_m.activate(|_| panic!("waiter init must not run"))
    });
    sleep(Duration::from_millis(50));
    let s = m.status();
    assert!(! s.active);
    assert_eq!(s.resident_entries, 4);
    assert!(m.index().is_ok());
    release_tx.send(()).unwrap();
    let a = initializer.join().unwrap();
    let b = waiter.join().unwrap();
    assert_eq!(a, b);
    assert!(matches!(a, Err(ManagerError::InitFailed { .. })));
}
