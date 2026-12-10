use crate::a::centroid_resolver::CentroidResolver;
use crate::a::prefix_resolver::PrefixResolver;
use crate::a::range_resolver::RangeResolver;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::a::subtree_resolver::SubtreeResolver;
use std::sync::Arc;

impl ScopeResolverRegistry {
    pub(crate) fn with_defaults() -> Self {
        let mut registry = Self::new();
        let defaults: [Arc<dyn ScopeResolver>; 4] = [
            Arc::new(RangeResolver),
            Arc::new(SubtreeResolver),
            Arc::new(PrefixResolver),
            Arc::new(CentroidResolver),
        ];
        for resolver in defaults {
            registry.resolvers.insert(resolver.kind(), resolver);
        }
        registry
    }
}

#[cfg(test)]
#[path = "test/impl_scope_resolver_registry_with_defaults.rs"]
mod tests;
