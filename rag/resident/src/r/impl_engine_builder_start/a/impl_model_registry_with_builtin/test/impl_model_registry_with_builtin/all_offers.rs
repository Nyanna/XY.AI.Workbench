use crate::a::resource_kind::ResourceKind;
use std::vec::Vec;

pub(crate) fn all_offers() -> Vec<ResourceKind> {
    vec![
        ResourceKind::Encoder, ResourceKind::Scorer, ResourceKind::Index,
        ResourceKind::Tokenizer,
    ]
}
