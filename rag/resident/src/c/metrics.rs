use crate::b::knee::Knee;
use crate::a::softmax::Softmax;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Metrics {
    pub(crate) count: usize,
    pub(crate) best: f32,
    pub(crate) worst: f32,
    pub(crate) mean: f64,
    pub(crate) std_dev: f64,
    pub(crate) gap: Option<f64>,
    pub(crate) spread: Option<f64>,
    pub(crate) z_score: Option<f64>,
    pub(crate) softmax: Option<Softmax>,
    pub(crate) knee: Option<Knee>,
}
