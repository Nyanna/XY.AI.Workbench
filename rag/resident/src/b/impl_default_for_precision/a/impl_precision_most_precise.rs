use crate::a::precision::Precision;

impl Precision {
    pub(crate) const MOST_PRECISE: Precision = Precision(u8::MAX);
}
