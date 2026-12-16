use crate::c::combination::Combination;
use crate::d::front_point::FrontPoint;
use crate::d::report_entry::ReportEntry;
use crate::g::run_calibration::a::describe::describe::describe;
use crate::b::outcome::Outcome::Measured;
use crate::a::stage_calibration::StageCalibration::Axis;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::string::String;
use std::vec::Vec;

pub(crate) fn build_front(
    entries: &[ReportEntry],
    log: &mut Vec<String>,
) -> (Vec<FrontPoint>, usize) {
    let mut points: Vec<FrontPoint> = Vec::new();
    let mut count = 0usize;
    for e in entries {
        if e.stage == Axis {
            continue;
        }
        count += 1;
        if let Measured { time, deviation, .. } = &e.outcome {
            points
                .push(FrontPoint {
                    combination: e.combination.clone(),
                    time: *time,
                    deviation: *deviation,
                });
        }
    }
    points
        .sort_by(|a, b| {
            a.time.cmp(&b.time).then_with(|| a.deviation.total_cmp(&b.deviation))
        });
    let mut front: Vec<FrontPoint> = Vec::new();
    for p in points {
        let keep = front.last().map_or(true, |l| p.deviation < l.deviation);
        log.push(
            format!(
                "{}: {} time={:?} deviation={}", if keep { "front" } else { "excluded" },
                describe(& p.combination), p.time, p.deviation
            ),
        );
        if keep {
            front.push(p);
        }
    }
    (front, count)
}
