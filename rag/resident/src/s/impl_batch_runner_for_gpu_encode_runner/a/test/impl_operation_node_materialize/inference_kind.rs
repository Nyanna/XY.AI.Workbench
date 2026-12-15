use crate::f::chain_kind::ChainKind;
use std::convert::Into;
use crate::f::chain_kind::ChainKind::Inference;

pub(crate) fn inference_kind() -> ChainKind {
    Inference {
        query: "q".into(),
        passage: "p".into(),
    }
}
