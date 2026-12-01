use crate::e::resource_requirements::ResourceRequirements;

#[derive(Debug)]
pub(crate) struct TestOpChain {
    pub(crate) index: usize,
    pub(crate) requirements: ResourceRequirements,
}
