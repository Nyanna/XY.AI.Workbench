use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

pub(crate) fn requirementsExpander(
    resource_kind: ResourceKind,
    environment: ExecutionEnvironment,
    model: &ModelId,
    index: Option<&IndexId>,
) -> ResourceRequirements {
    let resource = ResourceRequirements::new(resource_kind, environment)
        .with_model(model.clone());
    match index {
        Some(index) => resource.with_index(index.clone()),
        None => resource,
    }
}
