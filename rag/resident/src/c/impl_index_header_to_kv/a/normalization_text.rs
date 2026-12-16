use crate::a::normalization::Normalization;
use crate::a::normalization::Normalization::None;

pub(crate) fn normalization_text(n: Normalization) -> &'static str {
    match n {
        Normalization::L2 => "l2",
        None => "none",
    }
}
