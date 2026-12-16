use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;

pub(crate) fn reqs() -> ResourceRequirements {
    ResourceRequirements::new(ResourceKind::Encoder, ExecutionEnvironment::GpuOnly)
        .with_model(ModelId::new("m"))
}
