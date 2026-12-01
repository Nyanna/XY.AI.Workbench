use crate::c::capability_set::CapabilitySet;
use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::e::resource_requirements::ResourceRequirements;

impl ResourceRequirements {
    pub(crate) fn is_satisfied_by(&self, kind: DeviceKind, device_capabilities: &CapabilitySet) -> bool {
        self.environment.accepts(kind) && device_capabilities.satisfies(&self.capabilities)
    }
}
