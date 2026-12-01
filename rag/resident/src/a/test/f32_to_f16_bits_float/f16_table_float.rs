#[cfg(test)]
use crate::a::f32_to_f16_bits_float::tests::f16_to_f32_float::f16_to_f32Float;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn f16_tableFloat() -> Vec<f64> {
    (0..=0x7BFFu16).map(|h| f16_to_f32Float(h) as f64).collect()
}
