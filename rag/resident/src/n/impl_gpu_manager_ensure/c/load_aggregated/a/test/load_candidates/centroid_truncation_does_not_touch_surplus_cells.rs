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
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ids::ids;
#[cfg(test)]
use crate::n::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::tree_index::tree_index;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn centroid_truncation_does_not_touch_surplus_cells() {
    let mut index = tree_index();
    index.cells.remove(&4);
    let selector = FakeSelector::new(&[1, 4]);
    let out = ScopeResolverRegistry::default()
        .resolve(
            &Scope::Centroid {
                count: 1,
                radius: None,
            },
            &ctx(&index, Some(&selector)),
        );
    assert_eq!(ids(& out.unwrap()), vec![1, 2]);
}
