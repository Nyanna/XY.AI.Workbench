use crate::a::precision::Precision;

impl Precision {
    pub(crate) const fn new(level: u8) -> Precision {
        Precision(level)
    }
}
