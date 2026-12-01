use crate::h::scope_resolver_registry::ScopeResolverRegistry;

pub(crate) fn registryLoad() -> ScopeResolverRegistry {
    ScopeResolverRegistry::with_defaults()
}
