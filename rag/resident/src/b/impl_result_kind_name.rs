use crate::a::result_kind::ResultKind;
use crate::a::result_kind::ResultKind::Embeddings;
use crate::a::result_kind::ResultKind::EntryRefs;
use crate::a::result_kind::ResultKind::Hits;
use crate::a::result_kind::ResultKind::Scores;

impl ResultKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Embeddings => "embeddings",
            EntryRefs => "entry_refs",
            Hits => "hits",
            Scores => "scores",
        }
    }
}
