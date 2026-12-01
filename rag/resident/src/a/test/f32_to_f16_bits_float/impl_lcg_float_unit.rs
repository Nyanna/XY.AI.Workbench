#[cfg(test)]
use crate::a::f32_to_f16_bits_float::tests::lcg_float::LcgFloat;

impl LcgFloat {
    pub(crate) fn unit(&mut self) -> f32 {
        (self.next() as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}
