#[cfg(test)]
use crate::a::f32_to_f16_bits_float::tests::lcg_float::LcgFloat;

impl LcgFloat {
    pub(crate) fn next(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
}
