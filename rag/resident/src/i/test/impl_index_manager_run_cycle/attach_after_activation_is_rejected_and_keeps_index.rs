#[cfg(test)]
use crate::i::impl_index_manager_run_cycle::tests::fake_index_manager::FakeIndexManager;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::h::impl_index_manager_status::a::manager_status::ManagerStatus;
#[cfg(test)]
use crate::i::impl_index_manager_run_cycle::tests::manager_manager::managerManager;
use std::clone::Clone;
use std::result::Result::Ok;
use std::sync::Arc;

#[test]
fn attach_after_activation_is_rejected_and_keeps_index() {
    let m = managerManager();
    let first = FakeIndexManager::arc(2);
    m.attach(Arc::clone(&first));
    m.activate(|_| Ok(())).unwrap();
    assert!(! m.attach(Arc::clone(& first)));
    assert!(Arc::ptr_eq(& m.index().unwrap(), & first));
    assert!(m.status().active);
}
