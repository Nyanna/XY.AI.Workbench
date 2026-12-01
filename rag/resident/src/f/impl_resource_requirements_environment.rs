use crate::a::execution_environment::ExecutionEnvironment;
use crate::e::resource_requirements::ResourceRequirements;

impl ResourceRequirements {
    pub(crate) fn environment(&self) -> ExecutionEnvironment {
        self.environment
    }
}
