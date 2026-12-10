use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::h::impl_index_manager_status::a::manager_status::ManagerStatus;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::manager_manager::managerManager;
use std::string::ToString;

#[test]
fn initial_stateManager() {
    let m = managerManager();
    let s = m.status();
    assert!(! s.attached && ! s.active);
    assert_eq!(s.resident_entries, 0);
    assert_eq!(s.index_id.to_string(), "idx");
}
