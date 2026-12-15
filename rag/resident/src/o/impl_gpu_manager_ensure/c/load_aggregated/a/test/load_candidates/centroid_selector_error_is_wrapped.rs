use crate::c::entry_set::EntrySet;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::b::index_error::IndexError;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::tree_index::tree_index;
use std::convert::Into;
use std::default::Default;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use crate::b::index_error::IndexError::Backend;
use crate::d::scope::Scope::Centroid;

#[test]
fn centroid_selector_error_is_wrapped() {
    let index = tree_index();
    let mut selector = FakeSelector::new(&[]);
    selector.error = Some(Backend("boom".into()));
    let out = ScopeResolverRegistry::default()
        .resolve(
            &Centroid {
                count: 1,
                radius: None,
            },
            &ctx(&index, Some(&selector)),
        );
    assert_eq!(out, Err(ResolveError::Index(IndexError::Backend("boom".into()))));
}
