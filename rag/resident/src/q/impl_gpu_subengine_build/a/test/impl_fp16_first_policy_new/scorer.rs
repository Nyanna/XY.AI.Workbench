use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::resource_kind::ResourceKind::Scorer;

pub(crate) fn scorerScorer() -> ResourceRequirements {
    ResourceRequirements::new(Scorer, Any)
}
