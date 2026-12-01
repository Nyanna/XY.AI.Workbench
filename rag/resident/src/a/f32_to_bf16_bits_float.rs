/// Round-to-nearest-even conversion to bfloat16 bits; NaN becomes the canonical quiet NaN.
pub(crate) fn f32_to_bf16_bitsFloat(x: f32) -> u16 {
    let bits = x.to_bits();
    if bits & 0x7FFF_FFFF > 0x7F80_0000 {
        return ((bits >> 16) & 0x8000) as u16 | 0x7FC0;
    }
    (bits.wrapping_add(0x7FFF + ((bits >> 16) & 1)) >> 16) as u16
}

#[cfg(test)]
#[path = "test/f32_to_bf16_bits_float.rs"]
mod tests;
