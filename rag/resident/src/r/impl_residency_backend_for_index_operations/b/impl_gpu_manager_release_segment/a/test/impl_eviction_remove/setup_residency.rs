use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;

pub(crate) fn setupResidency() -> (Arc<MockFactory>, ResidencyController) {
    let factory = Arc::new(MockFactory::default());
    let controller = ResidencyController::new(factory.clone());
    (factory, controller)
}
