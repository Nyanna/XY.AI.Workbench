use crate::a::precision::Precision;

impl Precision {
    pub(crate) const fn level(self) -> u8 {
        self.0
    }
}

#[cfg(test)]
#[path = "test/impl_precision_level.rs"]
mod tests;
