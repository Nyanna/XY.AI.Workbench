use crate::a::access_method::AccessMethod;
use crate::c::entry_set::EntrySet;
use crate::a::prefix_resolver::PrefixResolver;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use crate::d::unsupported::unsupported::unsupported;
use std::ops::IndexMut;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl ScopeResolver for PrefixResolver {
    fn access_method(&self) -> AccessMethod {
        AccessMethod::Prefix
    }

    fn kind(&self) -> ScopeKind {
        ScopeKind::Prefix
    }

    fn resolve(
        &self,
        scope: &Scope,
        _ctx: &ResolveContext<'_>,
    ) -> Result<EntrySet, ResolveError> {
        let Scope::Prefix { bytes } = scope else {
            return Err(unsupported(self.access_method()));
        };
        Ok(prefix_set(bytes))
    }
}

fn prefix_set(bytes: &[u8]) -> EntrySet {
    if bytes.len() > 8 {
        return EntrySet::empty();
    }
    let mut lo = [0x00u8; 8];
    let mut hi = [0xFFu8; 8];
    lo[..bytes.len()].copy_from_slice(bytes);
    hi[..bytes.len()].copy_from_slice(bytes);
    let (lo, hi) = (u64::from_be_bytes(lo), u64::from_be_bytes(hi));
    EntrySet::from_ranges([lo..hi]).union(&EntrySet::from_ids([hi]))
}
