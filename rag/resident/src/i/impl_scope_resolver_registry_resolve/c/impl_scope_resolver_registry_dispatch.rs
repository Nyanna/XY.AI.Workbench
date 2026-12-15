use crate::a::access_method::AccessMethod;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::d::index::Index;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::a::stamp::Stamp;
use crate::d::unsupported::unsupported::unsupported;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::c::resolve_error::ResolveError::IndexUnavailable;
use crate::c::resolve_error::ResolveError::Unsupported;
use crate::d::scope::Scope::Set;

impl ScopeResolverRegistry {
    pub(crate) fn dispatch(
        &self,
        scope: &Scope,
        ctx: &ResolveContext<'_>,
    ) -> Result<EntrySet, ResolveError> {
        if let Set(set) = scope {
            return Ok(set.clone());
        }
        let index = ctx.index.ok_or(IndexUnavailable)?;
        if matches!(scope, Scope::All) {
            return Ok(
                EntrySet::from_entry_ids(index.stamps().into_iter().map(|(id, _)| id)),
            );
        }
        let resolver = self
            .resolvers
            .get(&scope.kind())
            .ok_or_else(|| Unsupported {
                method: scope.name().to_string(),
            })?;
        let method = resolver.access_method();
        if !index.access_methods().contains(&method) {
            return Err(unsupported(method));
        }
        resolver.resolve(scope, ctx)
    }
}
