use crate::a::result_kind::ResultKind;

impl ResultKind {
    pub(crate) fn name(self) -> &'static str {
        match self {
            ResultKind::Embeddings => "embeddings",
            ResultKind::EntryRefs => "entry_refs",
            ResultKind::Hits => "hits",
            ResultKind::Scores => "scores",
        }
    }
}
