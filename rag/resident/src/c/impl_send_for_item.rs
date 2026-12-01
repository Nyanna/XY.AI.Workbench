use crate::b::item::Item;
use std::marker::Send;
use std::marker::Sync;

unsafe impl<M: Send + Sync, P: Send, R: Send, E: Send> Send for Item<M, P, R, E> {}
