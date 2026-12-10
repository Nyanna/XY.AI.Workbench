#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::impl_index_manager_new::impl_index_manager_new::tests::mock_factory::MockFactory;
use crate::h::residency_controller::ResidencyController;
use std::clone::Clone;
use std::default::Default;
use std::sync::Arc;

pub(crate) fn setupResidency() -> (Arc<MockFactory>, ResidencyController) {
    let factory = Arc::new(MockFactory::default());
    let controller = ResidencyController::new(factory.clone());
    (factory, controller)
}
