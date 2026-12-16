use crate::c::resolve_error::ResolveError::IndexUnavailable;
use std::panic::resume_unwind;
use std::thread::scope as thread_scope;
use crate::e::cell_selector::CellSelector;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::d::index::Index;
use crate::o::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::e::load_request::LoadRequest;
use crate::c::loaded_entry::LoadedEntry;
use crate::o::impl_gpu_manager_ensure::a::loaded_load::LoadedLoad;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::load_candidates;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::Ord;
use std::collections::HashMap;
use std::convert::AsRef;
use std::convert::TryFrom;
use std::hash::Hash;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::vec::Vec;
use tracing::debug;

/// Bundles requests per index, loads each index exactly once and the indexes concurrently.
pub(crate) fn load_aggregated<I>(
    requests: Vec<LoadRequest<I>>,
    registry: &ScopeResolverRegistry,
    lookup: &(dyn Fn(&I) -> Option<Arc<dyn Index>> + Sync),
    cell_selector: Option<&dyn CellSelector>,
) -> Vec<IndexLoad<I>>
where
    I: Clone + Eq + Hash + Send + Sync,
{
    let mut position: HashMap<I, usize> = HashMap::new();
    let mut groups: Vec<(I, Vec<Scope>)> = Vec::new();
    for LoadRequest { index, scope } in requests {
        match position.get(&index) {
            Some(&slot) => groups[slot].1.push(scope),
            None => {
                position.insert(index.clone(), groups.len());
                groups.push((index, vec![scope]));
            }
        }
    }
    if groups.is_empty() {
        return Vec::new();
    }
    thread_scope(|s| {
        let handles: Vec<_> = groups
            .iter()
            .map(|(index, scopes)| {
                s.spawn(move || IndexLoad {
                    index: index.clone(),
                    result: load_index(index, scopes, registry, lookup, cell_selector),
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|handle| match handle.join() {
                Ok(load) => load,
                Err(payload) => resume_unwind(payload),
            })
            .collect()
    })
}

pub(crate) const MAX_PREALLOCATED_ENTRIES: usize = 1 << 16;

pub(crate) fn load_index<I>(
    key: &I,
    scopes: &[Scope],
    registry: &ScopeResolverRegistry,
    lookup: &(dyn Fn(&I) -> Option<Arc<dyn Index>> + Sync),
    cell_selector: Option<&dyn CellSelector>,
) -> Result<LoadedLoad, ResolveError> {
    let requests = scopes.len();
    let outcome = resolve_union(key, scopes, registry, lookup, cell_selector);
    let (index, union) = match outcome {
        Ok(pair) => pair,
        Err(error) => {
            debug!(requests, error = ? error, "load_aggregated index failed");
            return Err(error);
        }
    };
    debug!(requests, union = union.len(), "load_aggregated index");
    if union.is_empty() {
        return Ok(Vec::new());
    }
    let capacity = usize::try_from(union.len())
        .unwrap_or(MAX_PREALLOCATED_ENTRIES)
        .min(MAX_PREALLOCATED_ENTRIES);
    let mut loaded: LoadedLoad = Vec::with_capacity(capacity);
    load_candidates(index.as_ref(), &union, |id, entry| loaded.push((id, entry)));
    Ok(loaded)
}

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

#[cfg(test)]
#[path = "test/load_aggregated.rs"]
mod tests;
