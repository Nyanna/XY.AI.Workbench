use crate::c::resolve_error::ResolveError;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl ScopeResolverRegistry {
    pub(crate) fn register(&mut self, r: Arc<dyn ScopeResolver>) -> Result<(), ResolveError> {
        let kind = r.kind();
        if matches!(kind, ScopeKind::All | ScopeKind::Set)
            || self.resolvers.contains_key(&kind)
        {
            return Err(ResolveError::DuplicateResolver {
                kind,
            });
        }
        self.resolvers.insert(kind, r);
        Ok(())
    }
}

#[cfg(test)]
#[path = "test/impl_scope_resolver_registry_register.rs"]
mod tests;
