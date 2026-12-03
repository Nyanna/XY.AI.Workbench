use crate::a::precision::Precision;

impl Precision {
    pub const fn level(self) -> u8 {
        self.0
    }
}
