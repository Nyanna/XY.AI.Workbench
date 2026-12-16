use crate::d::scope::Scope::All;
use std::sync::mpsc::channel;
use std::thread::spawn;
use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::mock_backend_residency::MockBackendResidency;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::id_residency::idResidency;
use crate::a::lock::lock;
use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::registered::registered;
use std::clone::Clone;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::sync::Arc;

#[test]
fn different_indexes_run_in_parallel() {
    let (factory, controller) = registered(&["a", "b"]);
    let controller = Arc::new(controller);
    let (entered_tx, entered_rx) = channel();
    let (release_tx, release_rx) = channel();
    *lock(&factory.backend(&idResidency("a")).block) = Some((entered_tx, release_rx));
    let worker = {
        let c = Arc::clone(&controller);
        spawn(move || c.ensure(&idResidency("a"), &All))
    };
    entered_rx.recv().unwrap();
    assert_eq!(controller.ensure(& idResidency("b"), & All).unwrap().loaded, 3);
    release_tx.send(()).unwrap();
    worker.join().unwrap().unwrap();
}
