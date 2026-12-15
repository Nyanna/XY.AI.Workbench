use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::vec::Vec;
use std::thread::ThreadId;

pub(crate) type JobLog = Arc<Mutex<Vec<(u32, ThreadId, Result<CpuScoreResult, String>)>>>;
