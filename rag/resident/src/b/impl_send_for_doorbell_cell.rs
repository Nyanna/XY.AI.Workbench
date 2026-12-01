use crate::a::doorbell_cell::DoorbellCell;
use std::marker::Send;

unsafe impl Send for DoorbellCell {}
