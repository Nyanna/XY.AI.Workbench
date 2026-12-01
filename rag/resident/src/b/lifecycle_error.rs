use crate::a::resource_key_type::ResourceKey;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum LifecycleError {
    InvalidConfig,
    UnknownResource(ResourceKey),
    AlreadyRegistered(ResourceKey),
    /// Error text of a failed load/start.
    Failed(String),
}
