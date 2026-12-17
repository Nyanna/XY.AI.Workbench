use crate::a::precision::Precision;

impl Precision {
    pub const FASTEST: Precision = Precision(0);
}

#[cfg(test)]
#[path = "test/impl_precision_fastest.rs"]
mod tests;
