use crate::a::access_method::AccessMethod::Range;
use crate::a::access_method::AccessMethod;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::claims_kind::ClaimsKind;
use crate::c::entry_set::EntrySet;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use std::result::Result::Ok;
use std::result::Result;

impl ScopeResolver for ClaimsKind {
    fn access_method(&self) -> AccessMethod {
        Range
    }

    fn kind(&self) -> ScopeKind {
        self.0
    }

    fn resolve(
        &self,
        _scope: &Scope,
        _ctx: &ResolveContext<'_>,
    ) -> Result<EntrySet, ResolveError> {
        Ok(EntrySet::from_ids([42]))
    }
}
