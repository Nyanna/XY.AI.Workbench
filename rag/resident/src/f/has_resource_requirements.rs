use crate::e::resource_requirements::ResourceRequirements;

pub(crate) trait HasResourceRequirements {
    fn resource_requirements(&self) -> &ResourceRequirements;
}
