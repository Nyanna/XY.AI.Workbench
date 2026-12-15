use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread;
use std::vec::Vec;
use crate::d::scope::Scope::All;
use std::thread::spawn;

#[test]
fn concurrent_ensure_creates_one_backend() {
    let (factory, controller) = registered(&["a"]);
    let controller = Arc::new(controller);
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let c = Arc::clone(&controller);
            spawn(move || c.ensure(&idResidency("a"), &All).unwrap().loaded)
        })
        .collect();
    let loaded: u64 = handles.into_iter().map(|h| h.join().unwrap()).sum();
    assert_eq!(loaded, 3);
    assert_eq!(factory.create_calls.load(Ordering::SeqCst), 1);
}
