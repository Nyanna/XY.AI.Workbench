use crate::c::entry_set::EntrySet;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::result::Result::Ok;
use std::result::Result;
use tracing::debug;
use tracing::debug_span;

impl ScopeResolverRegistry {
    pub(crate) fn resolve(
        &self,
        scope: &Scope,
        ctx: &ResolveContext<'_>,
    ) -> Result<EntrySet, ResolveError> {
        let span = tracing::debug_span!("scope_resolve", method = scope.name());
        let _entered = span.enter();
        let result = self.dispatch(scope, ctx);
        if let Ok(set) = &result {
            tracing::debug!(count = set.len(), "scope resolved");
        }
        result
    }
}

#[cfg(test)]
#[path = "test/impl_scope_resolver_registry_resolve.rs"]
mod tests;
