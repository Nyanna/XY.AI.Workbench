use crate::a::batch_size_for::a::class_deadline::ClassDeadline;
use std::cmp::Ord;
use std::convert::TryFrom;
use std::option::Option::Some;

pub(crate) fn batch_size_for(
    token_budget: usize,
    bucket_len: usize,
    deadline: &ClassDeadline,
) -> usize {
    let by_budget = if bucket_len == 0 { 1 } else { (token_budget / bucket_len).max(1) };
    let Some(d) = deadline.max_batch_duration else {
        return by_budget;
    };
    let denom = (bucket_len as u128).saturating_mul(deadline.cost_per_token.as_nanos());
    if denom == 0 {
        return by_budget;
    }
    let by_deadline = usize::try_from(d.as_nanos() / denom).unwrap_or(usize::MAX).max(1);
    by_budget.min(by_deadline)
}

#[cfg(test)]
#[path = "test/batch_size_for.rs"]
mod tests;
