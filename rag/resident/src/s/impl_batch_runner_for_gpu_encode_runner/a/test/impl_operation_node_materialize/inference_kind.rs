use crate::f::chain_kind::ChainKind;
use crate::f::chain_kind::ChainKind::Inference;
use std::convert::Into;

pub(crate) fn inference_kind() -> ChainKind {
    Inference {
        query: "q".into(),
        passage: "p".into(),
    }
}
