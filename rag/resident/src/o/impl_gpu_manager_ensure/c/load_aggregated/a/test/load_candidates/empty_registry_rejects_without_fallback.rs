use crate::c::entry_set::EntrySet;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::tree_index::tree_index;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::unsupported_err::unsupported_err;
use std::option::Option::None;
use std::result::Result::Err;
use crate::d::scope::Scope::Centroid;
use crate::d::scope::Scope::Prefix;
use crate::d::scope::Scope::Range;
use crate::d::scope::Scope::Subtree;

#[test]
fn empty_registry_rejects_without_fallback() {
    let index = tree_index();
    let registry = ScopeResolverRegistry::new();
    let cases = [
        (Range { start: 0, end: 4 }, "range"),
        (Subtree { root: 10 }, "subtree"),
        (Prefix { bytes: vec![1] }, "prefix"),
        (
            Centroid {
                count: 1,
                radius: None,
            },
            "centroid",
        ),
    ];
    for (scope, name) in cases {
        assert_eq!(
            registry.resolve(& scope, & ctx(& index, None)), Err(unsupported_err(name))
        );
    }
}
