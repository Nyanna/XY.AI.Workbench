use crate::a::precision::Precision;

impl Precision {
    pub const fn new(level: u8) -> Precision {
        Precision(level)
    }
}
