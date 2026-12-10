#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::h::impl_index_manager_status::a::manager_status::ManagerStatus;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::manager_manager::managerManager;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn attach_once() {
    let m = managerManager();
    let first = FakeIndexManager::arc(3);
    assert!(m.attach(Arc::clone(& first)));
    assert!(! m.attach(Arc::clone(& first)));
    assert!(! m.attach(FakeIndexManager::arc(5)));
    assert_eq!(m.status().resident_entries, 3);
    assert!(Arc::ptr_eq(& m.index().unwrap(), & first));
}
