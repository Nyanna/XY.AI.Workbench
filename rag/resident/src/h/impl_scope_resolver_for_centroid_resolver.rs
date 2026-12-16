use crate::a::access_method::AccessMethod;
use crate::a::cell_id::CellId;
use crate::e::cell_selector::CellSelector;
use crate::a::centroid_resolver::CentroidResolver;
use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
use crate::f::resolve_context::ResolveContext;
use crate::c::resolve_error::ResolveError;
use crate::d::scope::Scope;
use crate::a::scope_kind::ScopeKind;
use crate::g::scope_resolver::ScopeResolver;
use crate::d::unsupported::unsupported::unsupported;
use crate::c::resolve_error::ResolveError::Index as ResolveErrorIndex;
use crate::c::resolve_error::ResolveError::IndexUnavailable;
use std::collections::HashSet;
use std::iter::Extend;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl ScopeResolver for CentroidResolver {
    fn access_method(&self) -> AccessMethod {
        AccessMethod::Centroid
    }

    fn kind(&self) -> ScopeKind {
        ScopeKind::Centroid
    }

    fn resolve(
        &self,
        scope: &Scope,
        ctx: &ResolveContext<'_>,
    ) -> Result<EntrySet, ResolveError> {
        let Scope::Centroid { count, radius } = scope else {
            return Err(unsupported(self.access_method()));
        };
        let index = ctx.index.ok_or(IndexUnavailable)?;
        let selector = ctx
            .cell_selector
            .ok_or_else(|| unsupported(self.access_method()))?;
        if *count == 0 {
            return Ok(EntrySet::empty());
        }
        let selected = selector
            .select(index, *count, *radius)
            .map_err(ResolveErrorIndex)?;
        let mut seen = HashSet::new();
        let cells = selected
            .into_iter()
            .filter(|c| seen.insert(c.0))
            .take(*count as usize);
        let mut ids: Vec<EntryId> = Vec::new();
        for cell in cells {
            let entries = index.cell_entries(cell).map_err(ResolveErrorIndex)?;
            ids.extend(entries);
        }
        Ok(EntrySet::from_entry_ids(ids))
    }
}
