use crate::a::advice_advice::AdviceAdvice::Random;
use crate::a::advice_advice::AdviceAdvice::Sequential;
use crate::b::hint_plan::HintPlan::Dense;
use crate::b::hint_plan::HintPlan::None;
use crate::b::hint_plan::HintPlan::Scattered;
use crate::b::hint_plan::HintPlan;
use crate::f::inner_index::InnerIndex;

impl InnerIndex {
    pub(crate) fn apply(&self, plan: &HintPlan) {
        match plan {
            None => {}
            Dense((offset, len)) => {
                self.hint(*offset, *len, Sequential)
            }
            Scattered(spans) => {
                for &(offset, len) in spans {
                    self.hint(offset, len, Random);
                }
            }
        }
    }
}
