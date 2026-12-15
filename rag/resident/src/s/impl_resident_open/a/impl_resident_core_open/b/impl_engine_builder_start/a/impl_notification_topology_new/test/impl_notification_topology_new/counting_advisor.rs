use crate::a::advice_advice::AdviceAdvice;
use std::sync::Mutex;
use std::vec::Vec;

pub(crate) struct CountingAdvisor(pub(crate) Mutex<Vec<(u64, u64, AdviceAdvice)>>);
