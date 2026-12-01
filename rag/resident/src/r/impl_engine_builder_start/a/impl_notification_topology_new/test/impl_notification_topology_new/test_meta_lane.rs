use crate::a::batch_key::BatchKey;
use crate::e::resource_requirements::ResourceRequirements;
use std::option::Option;
use std::vec::Vec;

pub(crate) struct TestMetaLane {
    pub(crate) key: Option<BatchKey>,
    pub(crate) lens: Vec<usize>,
    pub(crate) allowed: bool,
    pub(crate) requirements: ResourceRequirements,
}
