use crate::a::access_method::AccessMethod;
use crate::c::entry_set::EntrySet;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;

pub(crate) trait ScopeResolver: Send + Sync {
    fn kind(&self) -> ScopeKind;
    fn access_method(&self) -> AccessMethod;
    fn resolve(
        &self,
        scope: &Scope,
        ctx: &ResolveContext<'_>,
    ) -> Result<EntrySet, ResolveError>;
}

#[cfg(test)]
#[path = "test/scope_resolver.rs"]
mod tests;
