use crate::a::resource_key_type::ResourceKey;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

/// Idle-notification occasion: a free resource and no hit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct IdleNotice {
    pub(crate) key: ResourceKey,
    pub(crate) kind: ResourceKind,
    pub(crate) requirements: ResourceRequirements,
}
