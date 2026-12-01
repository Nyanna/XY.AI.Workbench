use crate::a::access_method::AccessMethod;
use crate::c::entry_set::EntrySet;
use crate::a::range_resolver::RangeResolver;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use crate::d::unsupported::unsupported::unsupported;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl ScopeResolver for RangeResolver {
    fn access_method(&self) -> AccessMethod {
        AccessMethod::Range
    }

    fn kind(&self) -> ScopeKind {
        ScopeKind::Range
    }

    fn resolve(
        &self,
        scope: &Scope,
        _ctx: &ResolveContext<'_>,
    ) -> Result<EntrySet, ResolveError> {
        match scope {
            Scope::Range { start, end } => Ok(EntrySet::from_ranges([*start..*end])),
            _ => Err(unsupported(self.access_method())),
        }
    }
}
