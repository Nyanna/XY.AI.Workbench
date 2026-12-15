use crate::a::batch_key::BatchKey;
use crate::l::impl_cpu_context_score::b::cpu_score_result::CpuScoreResult;
use crate::a::entry_id::EntryId;
use crate::a::index_id::IndexId;
use std::option::Option;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::thread;
use std::vec::Vec;
use std::thread::ThreadId;

pub(crate) struct ScoreJob {
    pub(crate) id: u32,
    pub(crate) index: IndexId,
    pub(crate) query: Vec<f32>,
    pub(crate) entries: Vec<EntryId>,
    pub(crate) key: Option<BatchKey>,
    pub(crate) log: Arc<Mutex<Vec<(u32, ThreadId, Result<CpuScoreResult, String>)>>>,
}
