use crate::a::resource_key_type::ResourceKey;
use std::collections::HashSet;
use std::default::Default;

#[derive(Default)]
pub(crate) struct IterationState {
    pub(crate) claimed: usize,
    pub(crate) inits_started: usize,
    pub(crate) busy: HashSet<ResourceKey>,
    pub(crate) free_observed: HashSet<ResourceKey>,
}
