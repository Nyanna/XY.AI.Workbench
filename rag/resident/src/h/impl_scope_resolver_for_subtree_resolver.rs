use crate::c::resolve_error::ResolveError::Index as ResolveErrorIndex;
use crate::c::resolve_error::ResolveError::IndexUnavailable;
use crate::a::access_method::AccessMethod;
use crate::c::entry_set::EntrySet;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::a::node_id::NodeId;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use crate::a::subtree_resolver::SubtreeResolver;
use crate::d::unsupported::unsupported::unsupported;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl ScopeResolver for SubtreeResolver {
    fn access_method(&self) -> AccessMethod {
        AccessMethod::Subtree
    }

    fn kind(&self) -> ScopeKind {
        ScopeKind::Subtree
    }

    fn resolve(
        &self,
        scope: &Scope,
        ctx: &ResolveContext<'_>,
    ) -> Result<EntrySet, ResolveError> {
        let Scope::Subtree { root } = scope else {
            return Err(unsupported(self.access_method()));
        };
        let index = ctx.index.ok_or(IndexUnavailable)?;
        let children = index.children(NodeId(*root)).map_err(ResolveErrorIndex)?;
        Ok(EntrySet::from_ids(children.into_iter().map(|n| n.0)))
    }
}
