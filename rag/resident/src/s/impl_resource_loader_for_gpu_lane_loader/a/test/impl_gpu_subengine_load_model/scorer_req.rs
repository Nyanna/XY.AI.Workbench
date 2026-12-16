use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::e::resource_requirements::ResourceRequirements;

pub(crate) fn scorer_req() -> ResourceRequirements {
    ResourceRequirements::new(Scorer, Any)
}
