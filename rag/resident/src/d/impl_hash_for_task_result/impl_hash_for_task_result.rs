use crate::a::entry_id::EntryId;
use crate::b::hit_result::HitResult;
use crate::a::result_kind::ResultKind;
use crate::c::task_result::TaskResult;
use std::hash::Hash;
use std::hash::Hasher;

impl Hash for TaskResult {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.kind().hash(state);
        match self {
            TaskResult::Embeddings(v) => {
                v.len().hash(state);
                for inner in v {
                    hash_f32_slice(inner, state);
                }
            }
            TaskResult::EntryRefs(v) => v.hash(state),
            TaskResult::Hits(v) => v.hash(state),
            TaskResult::Scores(v) => hash_f32_slice(v, state),
        }
    }
}

fn hash_f32_slice<H: Hasher>(v: &[f32], state: &mut H) {
    v.len().hash(state);
    for x in v {
        x.to_bits().hash(state);
    }
}
