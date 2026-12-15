use crate::a::access_method::AccessMethod;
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
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use crate::a::access_method::AccessMethod::Range;
use crate::d::scope::Scope::Centroid;

#[test]
fn centroid_check_order() {
    let scope = Centroid {
        count: 1,
        radius: None,
    };
    let registry = ScopeResolverRegistry::default();
    let selector = FakeSelector::new(&[1]);
    let undeclared = FakeIndexScope::new(&[Range]);
    assert_eq!(
        registry.resolve(& scope, & ctx(& undeclared, Some(& selector))),
        Err(unsupported_err("centroid"))
    );
    assert!(selector.calls().is_empty());
    let declared = tree_index();
    assert_eq!(
        registry.resolve(& scope, & ctx(& declared, None)),
        Err(unsupported_err("centroid"))
    );
    let no_index = ResolveContext {
        index: None,
        cell_selector: Some(&selector),
    };
    assert_eq!(
        registry.resolve(& scope, & no_index), Err(ResolveError::IndexUnavailable)
    );
}
