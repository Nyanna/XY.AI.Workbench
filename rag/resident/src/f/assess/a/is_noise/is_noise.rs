use crate::f::assess::a::is_noise::a::noise_floor::NOISE_FLOOR;

pub(crate) fn is_noise(deviation: f64) -> bool {
    deviation < NOISE_FLOOR
}
