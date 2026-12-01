use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::e::resource_requirements::ResourceRequirements;

impl OpMeta {
    pub(crate) fn resource(&self) -> &ResourceRequirements {
        self.descriptor.requirements()
    }
}
