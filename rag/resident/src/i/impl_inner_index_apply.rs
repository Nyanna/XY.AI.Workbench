use crate::a::advice_advice::AdviceAdvice;
use crate::b::hint_plan::HintPlan;
use crate::f::inner_index::InnerIndex;

impl InnerIndex {
    pub(crate) fn apply(&self, plan: &HintPlan) {
        match plan {
            HintPlan::None => {}
            HintPlan::Dense((offset, len)) => {
                self.hint(*offset, *len, AdviceAdvice::Sequential)
            }
            HintPlan::Scattered(spans) => {
                for &(offset, len) in spans {
                    self.hint(offset, len, AdviceAdvice::Random);
                }
            }
        }
    }
}
