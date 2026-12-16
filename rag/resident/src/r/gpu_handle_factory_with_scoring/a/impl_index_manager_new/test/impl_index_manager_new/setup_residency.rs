use crate::r::gpu_handle_factory_with_scoring::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;

pub(crate) fn setupResidency() -> (Arc<MockFactory>, ResidencyController) {
    let factory = Arc::new(MockFactory::default());
    let controller = ResidencyController::new(factory.clone());
    (factory, controller)
}
