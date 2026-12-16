use crate::a::index_id::IndexId;

pub(crate) fn idResidency(name: &str) -> IndexId {
    IndexId::new(name)
}
