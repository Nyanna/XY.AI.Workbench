use crate::a::pooling::Pooling;
use crate::a::pooling::Pooling::Cls;
use crate::a::pooling::Pooling::Mean;
use crate::a::pooling::Pooling::PerToken;

pub(crate) fn pooling_text(p: Pooling) -> &'static str {
    match p {
        Mean => "masked_mean",
        PerToken => "per_token",
        Cls => "cls",
    }
}
