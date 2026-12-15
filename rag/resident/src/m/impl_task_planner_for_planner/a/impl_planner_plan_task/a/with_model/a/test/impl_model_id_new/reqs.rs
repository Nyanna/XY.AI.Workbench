use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::a::execution_environment::ExecutionEnvironment::GpuOnly;
use crate::a::resource_kind::ResourceKind::Encoder;

pub(crate) fn reqs() -> ResourceRequirements {
    ResourceRequirements::new(Encoder, GpuOnly)
        .with_model(ModelId::new("m"))
}
