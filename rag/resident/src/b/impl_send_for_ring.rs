use crate::a::ring::Ring;
use std::marker::Send;

unsafe impl<T: Send> Send for Ring<T> {}
