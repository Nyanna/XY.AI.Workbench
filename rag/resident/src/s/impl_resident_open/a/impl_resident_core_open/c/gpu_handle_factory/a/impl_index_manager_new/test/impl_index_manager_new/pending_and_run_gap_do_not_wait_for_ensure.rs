use crate::a::ensure_summary::EnsureSummary;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::a::lock::lock;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::clone::Clone;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc;
use std::thread;
use crate::d::scope::Scope::All;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::mpsc::channel;
use std::thread::spawn;

#[test]
fn pending_and_run_gap_do_not_wait_for_ensure() {
    let (factory, controller) = registered(&["a"]);
    let controller = Arc::new(controller);
    let (entered_tx, entered_rx) = channel();
    let (release_tx, release_rx) = channel();
    let backend = factory.backend(&idResidency("a"));
    backend.gap_units.store(2, SeqCst);
    *lock(&backend.block) = Some((entered_tx, release_rx));
    let worker = {
        let c = Arc::clone(&controller);
        spawn(move || c.ensure(&idResidency("a"), &All))
    };
    entered_rx.recv().unwrap();
    assert_eq!(controller.pending(& idResidency("a")), Ok(false));
    assert_eq!(controller.run_gap(), 2);
    assert!(! controller.is_resident(& idResidency("a"), EntryId(1)));
    release_tx.send(()).unwrap();
    assert_eq!(worker.join().unwrap().unwrap().loaded, 3);
}
