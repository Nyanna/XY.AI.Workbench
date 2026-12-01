use crate::a::resource_key_type::ResourceKey;
use crate::e::resource_requirements::ResourceRequirements;
use std::clone::Clone;

/// A resource of this sub-engine. All slots together make up the "all busy" set.
#[derive(Debug, Clone)]
pub(crate) struct ResourceSlot {
    pub(crate) key: ResourceKey,
    pub(crate) requirements: ResourceRequirements,
}
