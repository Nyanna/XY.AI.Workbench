use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::h::impl_index_manager_status::a::manager_status::ManagerStatus;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::manager_manager::managerManager;
use std::result::Result::Ok;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

#[test]
fn activate_once() {
    let m = managerManager();
    m.attach(FakeIndexManager::arc(2));
    let calls = AtomicUsize::new(0);
    for _ in 0..3 {
        m.activate(|_| {
                calls.fetch_add(1, SeqCst);
                Ok(())
            })
            .unwrap();
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(m.status().active);
}
