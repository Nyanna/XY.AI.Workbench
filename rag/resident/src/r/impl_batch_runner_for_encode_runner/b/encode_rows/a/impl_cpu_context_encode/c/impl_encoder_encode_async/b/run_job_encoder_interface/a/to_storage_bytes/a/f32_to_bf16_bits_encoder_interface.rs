pub(crate) fn f32_to_bf16_bitsEncoderInterface(v: f32) -> u16 {
    let bits = v.to_bits();
    if v.is_nan() {
        return ((bits >> 16) as u16) | 0x0040;
    }
    let rounded = bits.wrapping_add(0x7FFF + ((bits >> 16) & 1));
    (rounded >> 16) as u16
}

#[cfg(test)]
#[path = "test/f32_to_bf16_bits_encoder_interface.rs"]
mod tests;
