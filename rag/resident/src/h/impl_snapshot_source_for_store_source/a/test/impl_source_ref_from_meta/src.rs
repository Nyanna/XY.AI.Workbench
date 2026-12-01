use crate::a::source_ref::SourceRef;

pub(crate) fn src() -> SourceRef {
    SourceRef::new("docs/a.txt", 3, 99)
}
