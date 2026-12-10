use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ids::ids;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::tree_index::tree_index;
use std::default::Default;
use std::option::Option::None;

#[test]
fn subtree_returns_children_without_root() {
    let index = tree_index();
    let out = ScopeResolverRegistry::default()
        .resolve(&Scope::Subtree { root: 10 }, &ctx(&index, None))
        .unwrap();
    assert_eq!(ids(& out), vec![3, 5, 9]);
    let leaf = ScopeResolverRegistry::default()
        .resolve(&Scope::Subtree { root: 11 }, &ctx(&index, None))
        .unwrap();
    assert!(leaf.is_empty());
}
