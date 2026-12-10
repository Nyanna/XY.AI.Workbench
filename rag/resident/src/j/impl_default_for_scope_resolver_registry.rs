use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::default::Default;

impl Default for ScopeResolverRegistry {
    fn default() -> Self {
        Self::with_defaults()
    }
}
