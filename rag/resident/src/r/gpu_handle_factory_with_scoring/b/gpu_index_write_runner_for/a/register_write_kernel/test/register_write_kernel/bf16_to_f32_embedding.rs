pub(crate) fn bf16_to_f32Embedding(h: u16) -> f32 {
    f32::from_bits((h as u32) << 16)
}
