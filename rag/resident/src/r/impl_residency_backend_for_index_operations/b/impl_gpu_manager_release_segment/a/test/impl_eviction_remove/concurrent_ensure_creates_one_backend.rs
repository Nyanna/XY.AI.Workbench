use crate::a::ensure_summary::EnsureSummary;
use crate::a::index_id::IndexId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use crate::b::residency_error_residency::ResidencyErrorResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::id_residency::idResidency;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::registered::registered;
use crate::d::scope::Scope::All;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::thread::spawn;
use std::vec::Vec;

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
