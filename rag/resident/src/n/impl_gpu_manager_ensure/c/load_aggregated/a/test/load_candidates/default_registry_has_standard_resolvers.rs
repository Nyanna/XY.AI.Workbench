use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::tree_index::tree_index;
use std::default::Default;
use std::option::Option::None;

#[test]
fn default_registry_has_standard_resolvers() {
    let registry = ScopeResolverRegistry::default();
    let index = tree_index();
    assert!(
        registry.resolve(& Scope::Range { start : 0, end : 2 }, & ctx(& index, None))
        .is_ok()
    );
    assert!(
        registry.resolve(& Scope::Prefix { bytes : vec![0] }, & ctx(& index, None))
        .is_ok()
    );
    assert!(
        registry.resolve(& Scope::Subtree { root : 10 }, & ctx(& index, None)).is_ok()
    );
}
