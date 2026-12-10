pub(crate) fn is_noise(deviation: f64) -> bool {
    deviation < NOISE_FLOOR
}

pub(crate) const NOISE_FLOOR: f64 = 1e-6;
