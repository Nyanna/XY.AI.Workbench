use crate::a::resource_key_type::ResourceKey;
use crate::e::resource_requirements::ResourceRequirements;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option;
use std::sync::Arc;

/// Determines the resource entry from the requirements. `None` skips the node.
pub(crate) type ResourceResolver = Arc<dyn Fn(&ResourceRequirements) -> Option<ResourceKey> + Send + Sync>;
