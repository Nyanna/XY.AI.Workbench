#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::fake_index_load::FakeIndexLoad;
use crate::d::index::Index;
use crate::o::impl_gpu_manager_ensure::b::index_load::IndexLoad;
use crate::e::load_request::LoadRequest;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::load_aggregated;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::registry_load::registryLoad;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::request_load::requestLoad;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::load_aggregated::tests::set_load::setLoad;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::sync::Arc;

#[test]
fn aggregated_propagates_thread_panics() {
    let lookup = |key: &u32| -> Option<Arc<dyn Index>> {
        if *key == 2 {
            panic!("lookup failed");
        }
        Some(Arc::new(FakeIndexLoad::new(&[1])))
    };
    let outcome = catch_unwind(
        AssertUnwindSafe(|| {
            load_aggregated(
                vec![requestLoad(1, setLoad(& [1])), requestLoad(2, setLoad(& [1]))],
                &registryLoad(),
                &lookup,
                None,
            )
        }),
    );
    assert!(outcome.is_err());
}
