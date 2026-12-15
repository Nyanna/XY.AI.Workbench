use crate::c::entry_set::EntrySet;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::tree_index::tree_index;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use crate::d::scope::Scope::Centroid;

#[test]
fn centroid_zero_count_skips_selector() {
    let index = tree_index();
    let selector = FakeSelector::new(&[1]);
    let out = ScopeResolverRegistry::default()
        .resolve(
            &Centroid {
                count: 0,
                radius: None,
            },
            &ctx(&index, Some(&selector)),
        )
        .unwrap();
    assert!(out.is_empty());
    assert!(selector.calls().is_empty());
}
