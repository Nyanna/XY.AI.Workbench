use crate::f::has_resource_requirements::HasResourceRequirements;
use crate::h::op_meta::OpMeta;
use crate::e::resource_requirements::ResourceRequirements;

impl HasResourceRequirements for OpMeta {
    fn resource_requirements(&self) -> &ResourceRequirements {
        self.resource()
    }
}
