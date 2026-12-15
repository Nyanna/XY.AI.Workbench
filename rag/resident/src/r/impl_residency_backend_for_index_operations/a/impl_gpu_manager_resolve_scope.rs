use crate::c::entry_set::EntrySet;
use crate::m::gpu_manager::GpuManager;
use crate::e::gpu_manager_error::GpuManagerError;
use crate::l::inner_state::InnerState;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use std::ops::Deref;
use std::option::Option::Some;
use std::result::Result;
use crate::e::gpu_manager_error::GpuManagerError::Resolve;

impl GpuManager {
    /// Resolves the scope through the resolver registry; there is no fallback to all entries.
    pub(crate) fn resolve_scope(&self, scope: &Scope) -> Result<EntrySet, GpuManagerError> {
        let inner = &*self.inner;
        let index = inner.index()?;
        let ctx = ResolveContext {
            index: Some(&*index),
            cell_selector: inner.cell_selector.as_deref(),
        };
        inner.resolver.resolve(scope, &ctx).map_err(Resolve)
    }
}
