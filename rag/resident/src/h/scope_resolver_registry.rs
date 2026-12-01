use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use std::collections::HashMap;
use std::sync::Arc;

pub(crate) struct ScopeResolverRegistry {
    pub(crate) resolvers: HashMap<ScopeKind, Arc<dyn ScopeResolver>>,
}

#[cfg(test)]
#[path = "test/scope_resolver_registry.rs"]
mod tests;
