use crate::a::access_method::AccessMethod;
use crate::a::centroid_resolver::CentroidResolver;
use crate::a::prefix_resolver::PrefixResolver;
use crate::a::range_resolver::RangeResolver;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use crate::a::subtree_resolver::SubtreeResolver;

#[test]
fn resolvers_report_kind_and_method() {
    assert_eq!(RangeResolver.kind(), ScopeKind::Range);
    assert_eq!(RangeResolver.access_method(), AccessMethod::Range);
    assert_eq!(SubtreeResolver.kind(), ScopeKind::Subtree);
    assert_eq!(SubtreeResolver.access_method(), AccessMethod::Subtree);
    assert_eq!(PrefixResolver.kind(), ScopeKind::Prefix);
    assert_eq!(PrefixResolver.access_method(), AccessMethod::Prefix);
    assert_eq!(CentroidResolver.kind(), ScopeKind::Centroid);
    assert_eq!(CentroidResolver.access_method(), AccessMethod::Centroid);
}
