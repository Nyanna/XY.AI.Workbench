use crate::a::hit_topk::HitTopk;

pub(crate) fn hitReference(offset: u64, score: f32) -> HitTopk {
    HitTopk { offset, score }
}
