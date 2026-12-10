#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::fake_index_manager::FakeIndexManager;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::h::impl_index_manager_status::a::manager_status::ManagerStatus;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::manager_manager::managerManager;
use std::cmp::PartialEq;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn failure_then_retry() {
    let m = managerManager();
    m.attach(FakeIndexManager::arc(0));
    let err = m.activate(|_| Err("boom".to_string())).unwrap_err();
    assert!(
        matches!(& err, ManagerError::InitFailed { reason, .. } if reason == "boom")
    );
    assert!(err.to_string().contains("idx"));
    assert!(! m.status().active);
    let err = m.activate(|_| panic!("x")).unwrap_err();
    assert!(
        matches!(& err, ManagerError::InitFailed { reason, .. } if reason ==
        "init panicked")
    );
    assert!(! m.status().active);
    m.activate(|_| Ok(())).unwrap();
    assert!(m.status().active);
}
