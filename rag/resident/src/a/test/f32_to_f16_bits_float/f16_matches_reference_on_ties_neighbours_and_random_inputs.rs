#[cfg(test)]
use crate::a::f32_to_f16_bits_float::tests::lcg_float::LcgFloat;
#[cfg(test)]
use crate::a::f32_to_f16_bits_float::tests::f16_table_float::f16_tableFloat;
use crate::a::f32_to_f16_bits_float::f32_to_f16_bitsFloat;
#[cfg(test)]
use crate::a::f32_to_f16_bits_float::tests::ref_f16::ref_f16;
use std::iter::Extend;
use std::ops::Index;
use std::vec::Vec;

#[test]
fn f16_matches_reference_on_ties_neighbours_and_random_inputs() {
    let table = f16_tableFloat();
    let mut inputs: Vec<f32> = Vec::new();
    for lo in 0..0x7BFFusize {
        let mid = ((table[lo] + table[lo + 1]) / 2.0) as f32;
        let b = mid.to_bits();
        inputs.extend([f32::from_bits(b - 1), mid, f32::from_bits(b + 1)]);
    }
    let mut rng = LcgFloat(7);
    for _ in 0..200_000 {
        inputs.push(f32::from_bits(rng.next()));
    }
    for _ in 0..50_000 {
        inputs.push(rng.unit() * 70_000.0);
        inputs.push(rng.unit() * 1e-4);
    }
    for x in inputs {
        for v in [x, -x] {
            assert_eq!(f32_to_f16_bitsFloat(v), ref_f16(&table, v), "{:#010x}", v.to_bits());
        }
    }
}
