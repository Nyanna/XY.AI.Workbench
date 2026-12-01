use crate::e::operation_config::OperationConfig;
use crate::h::planned_operation::PlannedOperation;

impl PlannedOperation {
    pub(crate) fn config(&self) -> &OperationConfig {
        &self.config
    }
}
