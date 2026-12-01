use crate::a::hit_topk::HitTopk;
use crate::c::max_sim_error::MaxSimError;
use crate::f::top_k_request::TopKRequest;
use std::marker::Send;
use std::marker::Sync;
use std::result::Result;
use std::vec::Vec;

pub(crate) trait MaxSimOp: Send + Sync {
    fn top_k(&self, req: &TopKRequest<'_>) -> Result<Vec<Vec<HitTopk>>, MaxSimError>;
}
