use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::c::task_result::tests::h_::h;

#[test]
fn float_equality_is_bitwise() {
    let nan = f32::NAN;
    assert_eq!(TaskResult::Scores(vec![nan]), TaskResult::Scores(vec![nan]));
    assert_ne!(TaskResult::Scores(vec![0.0]), TaskResult::Scores(vec![- 0.0]));
    assert_eq!(h(& TaskResult::Scores(vec![nan])), h(& TaskResult::Scores(vec![nan])));
}
