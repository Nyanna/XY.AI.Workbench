use crate::a::batch_key::BatchKey;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option;

pub(crate) struct JobMeta {
    pub(crate) key: Option<BatchKey>,
    pub(crate) requirements: ResourceRequirements,
}
