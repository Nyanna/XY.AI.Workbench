#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::d::index::Index;
use crate::o::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::e::load_request::LoadRequest;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::indexes::indexes;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::load_aggregated;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::registry_load::registryLoad;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::request_load::requestLoad;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::set_load::setLoad;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;

#[test]
fn aggregated_calls_lookup_once_per_index() {
    let idx = indexes(vec![(1, FakeIndexLoad::new(& [1, 2])), (2, FakeIndexLoad::new(& [1]))]);
    let calls = Mutex::new(Vec::new());
    let lookup = |key: &u32| {
        calls.lock().unwrap().push(*key);
        idx.get(key).map(|i| Arc::clone(i) as Arc<dyn Index>)
    };
    let requests = vec![
        requestLoad(1, setLoad(& [1])), requestLoad(2, setLoad(& [1])), requestLoad(1, setLoad(& [2])),
        requestLoad(1, Scope::All),
    ];
    let out = load_aggregated(requests, &registryLoad(), &lookup, None);
    assert_eq!(out.len(), 2);
    let mut calls = calls.into_inner().unwrap();
    calls.sort_unstable();
    assert_eq!(calls, vec![1, 2]);
}
