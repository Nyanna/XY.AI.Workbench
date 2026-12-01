use crate::a::doorbell_cell::DoorbellCell;
use std::marker::Sync;

unsafe impl Sync for DoorbellCell {}
