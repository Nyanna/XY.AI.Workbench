use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::impl_index_manager_new::a::impl_index_manager_with_observer::tests::manager_manager::managerManager;
use crate::b::manager_error::ManagerError::IndexUnavailable;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;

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
