pub(crate) fn f16_to_f32Projection(h: u16) -> f32 {
    let sign = ((h as u32) & 0x8000) << 16;
    let exp = ((h >> 10) & 0x1f) as u32;
    let man = (h & 0x3ff) as u32;
    let bits = if exp == 0 {
        if man == 0 {
            sign
        } else {
            let shift = man.leading_zeros() - 21;
            let mantissa = (man << shift) & 0x3ff;
            sign | ((113 - shift) << 23) | (mantissa << 13)
        }
    } else if exp == 0x1f {
        sign | 0x7f80_0000 | (man << 13)
    } else {
        sign | ((exp + 112) << 23) | (man << 13)
    };
    f32::from_bits(bits)
}

#[cfg(test)]
#[path = "test/f16_to_f32_projection.rs"]
mod tests;
