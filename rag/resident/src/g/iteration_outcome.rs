use crate::f::idle_notice::IdleNotice;
use crate::a::resource_key_type::ResourceKey;
use std::default::Default;
use std::vec::Vec;

#[derive(Debug, Default)]
pub(crate) struct IterationOutcome {
    pub(crate) claimed: usize,
    pub(crate) inits_started: usize,
    pub(crate) idle: Vec<IdleNotice>,
    pub(crate) evicted: Vec<ResourceKey>,
}
