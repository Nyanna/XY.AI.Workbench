use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::b::index_error::IndexError;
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
use std::result::Result::Err;

#[test]
fn subtree_passes_index_errors_through() {
    let index = tree_index();
    let out = ScopeResolverRegistry::default()
        .resolve(&Scope::Subtree { root: 99 }, &ctx(&index, None));
    assert_eq!(out, Err(ResolveError::Index(IndexError::NotFound)));
}
