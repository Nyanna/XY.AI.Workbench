use crate::a::access_method::AccessMethod;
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
use std::option::Option::None;

#[test]
fn all_lists_stamps_without_reading_and_needs_no_method() {
    let index = FakeIndexScope::new(&[]).with_entries(&[7, 2, 9]);
    let registry = ScopeResolverRegistry::new();
    let out = registry.resolve(&Scope::All, &ctx(&index, None)).unwrap();
    assert_eq!(ids(& out), vec![2, 7, 9]);
    assert!(index.reads.lock().unwrap().is_empty());
}
