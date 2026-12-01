use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Softmax {
    pub(crate) temperature: f32,
    pub(crate) probabilities: Vec<f64>,
    pub(crate) top_probability: f64,
    pub(crate) entropy: f64,
}
