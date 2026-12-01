use crate::b::launch_args::LaunchArgs;
use crate::j::impl_launcher_launch::a::launch_report::LaunchReport;

#[test]
fn launch_report_is_copy_and_comparable() {
    let args = LaunchArgs { root: 1, epoch: 2 };
    let report = LaunchReport {
        args,
        productive: true,
    };
    let copy = report;
    assert_eq!(report, copy);
}
