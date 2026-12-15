use crate::a::advice::Advice;
use crate::b::hint_plan::HintPlan;
use crate::f::inner_index::InnerIndex;
use crate::a::advice::Advice::Random;
use crate::a::advice::Advice::Sequential;
use crate::b::hint_plan::HintPlan::Dense;
use crate::b::hint_plan::HintPlan::None;
use crate::b::hint_plan::HintPlan::Scattered;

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
