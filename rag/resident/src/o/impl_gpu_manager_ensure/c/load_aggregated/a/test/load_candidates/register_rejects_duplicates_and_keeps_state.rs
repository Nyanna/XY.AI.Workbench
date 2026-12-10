use crate::c::entry_set::EntrySet;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::a::range_resolver::RangeResolver;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ids::ids;
#[cfg(test)]
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::tree_index::tree_index;
use std::option::Option::None;
use std::result::Result::Err;
use std::sync::Arc;

#[test]
fn register_rejects_duplicates_and_keeps_state() {
    let mut registry = ScopeResolverRegistry::with_defaults();
    assert_eq!(
        registry.register(Arc::new(RangeResolver)), Err(ResolveError::DuplicateResolver {
        kind : ScopeKind::Range })
    );
    let index = tree_index();
    let out = registry
        .resolve(&Scope::Range { start: 1, end: 3 }, &ctx(&index, None))
        .unwrap();
    assert_eq!(ids(& out), vec![1, 2]);
}
