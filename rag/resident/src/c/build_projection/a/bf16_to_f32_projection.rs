pub(crate) fn bf16_to_f32Projection(b: u16) -> f32 {
    f32::from_bits((b as u32) << 16)
}

#[cfg(test)]
#[path = "test/bf16_to_f32_projection.rs"]
mod tests;
