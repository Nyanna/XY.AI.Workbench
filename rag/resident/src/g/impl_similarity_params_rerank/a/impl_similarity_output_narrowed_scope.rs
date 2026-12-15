use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::b::hit_result::HitResult;
use crate::d::scope::Scope;
use crate::c::similarity_output::SimilarityOutput;
use std::iter::Iterator;
use crate::d::scope::Scope::Set;

impl SimilarityOutput {
    pub(crate) fn narrowed_scope(&self) -> Scope {
        Set(
            EntrySet::from_entry_ids(self.per_query.iter().flatten().map(|h| h.id)),
        )
    }
}
