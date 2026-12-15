pub(crate) fn val(seed: usize) -> f32 {
    ((seed * 37 % 17) as f32 - 8.0) / 8.0
}
