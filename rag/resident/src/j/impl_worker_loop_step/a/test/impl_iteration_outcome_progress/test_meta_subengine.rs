use crate::e::resource_requirements::ResourceRequirements;

pub(crate) struct TestMetaSubengine {
    pub(crate) requirementsSubengine: ResourceRequirements,
    pub(crate) allowed: bool,
}
