use crate::a::scope_kind::ScopeKind;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::collections::HashMap;

impl ScopeResolverRegistry {
    pub(crate) fn new() -> Self {
        Self { resolvers: HashMap::new() }
    }
}

#[cfg(test)]
#[path = "test/impl_scope_resolver_registry_new.rs"]
mod tests;
