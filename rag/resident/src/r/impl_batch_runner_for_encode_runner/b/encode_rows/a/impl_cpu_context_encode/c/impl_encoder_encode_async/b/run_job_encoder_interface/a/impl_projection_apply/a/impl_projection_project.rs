use crate::a::projection::Projection;
use std::iter::Iterator;
use std::ops::Index;
use std::ops::Mul;
use std::option::Option::Some;
use std::vec::Vec;

impl Projection {
    pub(crate) fn project(&self, v: &[f32]) -> Vec<f32> {
        let mut out = Vec::with_capacity(self.output_dim);
        for row in 0..self.output_dim {
            let w = &self.weight[row * self.input_dim..(row + 1) * self.input_dim];
            let mut acc = 0.0f32;
            for (a, b) in w.iter().zip(v) {
                acc += a * b;
            }
            if let Some(bias) = &self.bias {
                acc += bias[row];
            }
            out.push(acc);
        }
        out
    }
}
