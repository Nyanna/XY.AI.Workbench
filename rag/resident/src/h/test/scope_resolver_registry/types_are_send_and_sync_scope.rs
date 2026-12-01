use crate::a::centroid_resolver::CentroidResolver;
use crate::a::prefix_resolver::PrefixResolver;
use crate::a::range_resolver::RangeResolver;
use crate::c::resolve_error::ResolveError;
use crate::h::scope_resolver_registry::ScopeResolverRegistry;
use crate::a::subtree_resolver::SubtreeResolver;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn types_are_send_and_syncScope() {
    fn check<T: Send + Sync>() {}
    check::<ScopeResolverRegistry>();
    check::<ResolveError>();
    check::<RangeResolver>();
    check::<SubtreeResolver>();
    check::<PrefixResolver>();
    check::<CentroidResolver>();
}
