use crate::a::ring::Ring;
use std::marker::Send;
use std::marker::Sync;

unsafe impl<T: Send> Sync for Ring<T> {}
