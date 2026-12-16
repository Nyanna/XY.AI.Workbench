use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::a::result_kind::ResultKind;
use crate::c::task_result::TaskResult;
use crate::c::task_result::TaskResult::Embeddings;
use crate::c::task_result::TaskResult::EntryRefs;
use crate::c::task_result::TaskResult::Hits;
use crate::c::task_result::TaskResult::Scores;
use std::hash::Hash;
use std::hash::Hasher;

impl Hash for TaskResult {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.kind().hash(state);
        match self {
            Embeddings(v) => {
                v.len().hash(state);
                for inner in v {
                    hash_f32_slice(inner, state);
                }
            }
            EntryRefs(v) => v.hash(state),
            Hits(v) => v.hash(state),
            Scores(v) => hash_f32_slice(v, state),
        }
    }
}

fn hash_f32_slice<H: Hasher>(v: &[f32], state: &mut H) {
    v.len().hash(state);
    for x in v {
        x.to_bits().hash(state);
    }
}
