use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_residency::MockBackendResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::d::scope::Scope;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::a::lock::lock;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::registered::registered;
use std::clone::Clone;
use std::ops::DerefMut;
use std::option::Option::Some;
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::thread::spawn;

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
    assert_eq!(controller.ensure(& idResidency("b"), & Scope::All).unwrap().loaded, 3);
    release_tx.send(()).unwrap();
    worker.join().unwrap().unwrap();
}
