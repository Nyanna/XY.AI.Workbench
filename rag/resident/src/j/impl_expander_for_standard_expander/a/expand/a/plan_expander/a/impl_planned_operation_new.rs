use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::h::planned_operation::PlannedOperation;

impl PlannedOperation {
    pub(crate) fn new(descriptor: OperationDescriptor, config: OperationConfig) -> Self {
        Self { descriptor, config }
    }
}
