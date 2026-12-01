#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::d::index::Index;
use crate::n::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::e::load_request::LoadRequest;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::load_aggregated;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::registry_load::registryLoad;
use std::clone::Clone;
use std::collections::HashMap;
use std::option::Option::None;
use std::sync::Arc;
use std::vec::Vec;

pub(crate) fn runLoad(
    requests: Vec<LoadRequest<u32>>,
    indexes: &HashMap<u32, Arc<FakeIndexLoad>>,
) -> Vec<IndexLoad<u32>> {
    let lookup = |keyLoad: &u32| indexes.get(keyLoad).map(|i| Arc::clone(i) as Arc<dyn Index>);
    load_aggregated(requests, &registryLoad(), &lookup, None)
}
