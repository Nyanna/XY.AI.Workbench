use crate::e::cell_selector::CellSelector;
use crate::c::entry_set::EntrySet;
use crate::d::index::Index;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::c::resolve_error::ResolveError::IndexUnavailable;
use std::convert::AsRef;
use std::marker::Sync;
use std::ops::Fn;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

pub(crate) fn resolve_union<I>(
    key: &I,
    scopes: &[Scope],
    registry: &ScopeResolverRegistry,
    lookup: &(dyn Fn(&I) -> Option<Arc<dyn Index>> + Sync),
    cell_selector: Option<&dyn CellSelector>,
) -> Result<(Arc<dyn Index>, EntrySet), ResolveError> {
    let index = lookup(key).ok_or(IndexUnavailable)?;
    let ctx = ResolveContext {
        index: Some(index.as_ref()),
        cell_selector,
    };
    let mut union = EntrySet::empty();
    for scope in scopes {
        let set = registry.resolve(scope, &ctx)?;
        union = union.union(&set);
    }
    Ok((index, union))
}
