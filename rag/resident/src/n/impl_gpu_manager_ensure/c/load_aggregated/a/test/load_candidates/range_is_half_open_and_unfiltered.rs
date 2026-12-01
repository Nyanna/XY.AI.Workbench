use crate::a::access_method::AccessMethod;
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
use std::default::Default;
use std::option::Option::None;

#[test]
fn range_is_half_open_and_unfiltered() {
    let index = FakeIndexScope::new(&[AccessMethod::Range]).with_entries(&[1]);
    let registry = ScopeResolverRegistry::default();
    let out = registry
        .resolve(&Scope::Range { start: 3, end: 6 }, &ctx(&index, None))
        .unwrap();
    assert_eq!(ids(& out), vec![3, 4, 5]);
    assert_eq!(index.touches(), 0);
}
