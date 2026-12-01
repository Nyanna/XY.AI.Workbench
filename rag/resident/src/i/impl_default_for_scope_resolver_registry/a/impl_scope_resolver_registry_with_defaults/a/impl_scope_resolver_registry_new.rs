use crate::a::scope_kind::ScopeKind;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::collections::HashMap;

impl ScopeResolverRegistry {
    pub(crate) fn new() -> Self {
        Self { resolvers: HashMap::new() }
    }
}
