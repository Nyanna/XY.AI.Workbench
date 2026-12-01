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
use std::default::Default;
use std::option::Option::None;

#[test]
fn range_empty_and_reversed_yield_empty() {
    let index = FakeIndexScope::new(&[AccessMethod::Range]);
    let registry = ScopeResolverRegistry::default();
    for (start, end) in [(5, 5), (9, 2), (u64::MAX, u64::MAX), (u64::MAX, 0)] {
        let out = registry
            .resolve(&Scope::Range { start, end }, &ctx(&index, None))
            .unwrap();
        assert!(out.is_empty(), "{start}..{end}");
    }
}
