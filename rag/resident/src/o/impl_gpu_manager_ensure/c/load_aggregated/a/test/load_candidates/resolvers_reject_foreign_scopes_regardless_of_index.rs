use crate::a::access_method::AccessMethod;
use crate::a::centroid_resolver::CentroidResolver;
use crate::c::entry_set::EntrySet;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_index_scope::FakeIndexScope;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::fake_selector::FakeSelector;
use crate::a::prefix_resolver::PrefixResolver;
use crate::a::range_resolver::RangeResolver;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use crate::a::subtree_resolver::SubtreeResolver;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::ctx::ctx;
use crate::d::unsupported::a::method_name::method_name;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::tree_index::tree_index;
use crate::o::impl_gpu_manager_ensure::c::load_aggregated::a::load_candidates::tests::unsupported_err::unsupported_err;
use std::cmp::PartialEq;
use std::default::Default;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::sync::Arc;
use crate::d::scope::Scope::All;
use crate::d::scope::Scope::Centroid;
use crate::d::scope::Scope::Prefix;
use crate::d::scope::Scope::Range;
use crate::d::scope::Scope::Set;
use crate::d::scope::Scope::Subtree;

#[test]
fn resolvers_reject_foreign_scopes_regardless_of_index() {
    let index = tree_index();
    let selector = FakeSelector::new(&[1]);
    let contexts = [ResolveContext::default(), ctx(&index, Some(&selector))];
    let foreign = [
        All,
        Set(EntrySet::empty()),
        Range { start: 0, end: 1 },
        Subtree { root: 10 },
        Prefix { bytes: vec![1] },
        Centroid {
            count: 1,
            radius: None,
        },
    ];
    let resolvers: [Arc<dyn ScopeResolver>; 4] = [
        Arc::new(RangeResolver),
        Arc::new(SubtreeResolver),
        Arc::new(PrefixResolver),
        Arc::new(CentroidResolver),
    ];
    for resolver in &resolvers {
        for scope in foreign.iter().filter(|s| s.kind() != resolver.kind()) {
            for c in &contexts {
                assert_eq!(
                    resolver.resolve(scope, c), Err(unsupported_err(method_name(resolver
                    .access_method()))), "{:?} / {scope:?}", resolver.kind()
                );
            }
        }
    }
    assert_eq!(index.touches(), 0);
    assert!(selector.calls().is_empty());
}
