use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::b::manager_error::ManagerError;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::manager_manager::managerManager;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use crate::b::manager_error::ManagerError::IndexUnavailable;

#[test]
fn unavailable_without_index() {
    let m = managerManager();
    let err = IndexUnavailable {
        index_id: m.index_id().clone(),
    };
    assert_eq!(m.index().err(), Some(err.clone()));
    let mut called = false;
    assert_eq!(m.activate(| _ | { called = true; Ok(()) }), Err(err.clone()));
    assert_eq!(m.run_cycle("c", | _ | { called = true; }), Err(err));
    assert!(! called);
}
