use super::*;
use crate::resident::_d::_c::_b::_a::_9::_8::_7::_6::_5::_4::_3::_2::_1::layout::DType;
use std::collections::HashMap;
#[test]
fn types_are_send_syncCalibration() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    assert_send_sync::<TargetCalibration>();
    assert_send_sync::<Combination>();
    assert_send_sync::<CalibrationConfig>();
    assert_send_sync::<CalibrationReport>();
    assert_send_sync::<CalibrationError>();
    assert_send_sync::<ProbeError>();
}
struct MockBackendCalibration {
    table: HashMap<Combination, (f64, u64)>,
    fatal_on: Option<Combination>,
    unavailable_time: bool,
}
impl MockBackendCalibration {
    fn new(entries: Vec<(Combination, f64, u64)>) -> Self {
        MockBackendCalibration {
            table: entries.into_iter().map(|(c, d, t)| (c, (d, t))).collect(),
            fatal_on: None,
            unavailable_time: false,
        }
    }
}
impl CalibrationBackend for MockBackendCalibration {
    fn deviation(&self, c: &Combination, _: &[usize]) -> Result<f64, ProbeError> {
        if self.fatal_on.as_ref() == Some(c) {
            return Err(ProbeError::Fatal("boom".into()));
        }
        Ok(self.table.get(c).map_or(0.0, |e| e.0))
    }
    fn time(
        &self,
        c: &Combination,
        _: &[usize],
        _: Duration,
        _: Duration,
    ) -> Result<Duration, ProbeError> {
        if self.unavailable_time {
            return Err(ProbeError::Unavailable);
        }
        Ok(Duration::from_micros(self.table.get(c).map_or(100, |e| e.1)))
    }
}
fn comboCalibration(pairs: &[(&str, &str)]) -> Combination {
    Combination::from_values(
        pairs.iter().map(|(a, v)| (AxisCapability::new(a), ValueCapability::new(v))).collect(),
        )
        .unwrap()
}
fn bt(batch: &str, tile: &str) -> Combination {
    Combination::new()
        .with(axes::batch_sizeCapability(), ValueCapability::new(batch))
        .unwrap()
        .with(axes::tile_size(), ValueCapability::new(tile))
        .unwrap()
}
fn capsCalibration() -> CapabilitySet {
    CapabilitySet::new()
        .with(axes::batch_sizeCapability(), "1")
        .with(axes::batch_sizeCapability(), "8")
        .with(axes::tile_size(), "16")
}
fn modelCalibration() -> ModelDescriptor {
    ModelDescriptor::e5_small_repo_default(DType::F32)
}
fn target() -> TargetCalibration {
    TargetCalibration {
        subengine: "gpu".into(),
        model_id: modelCalibration().model_id,
    }
}
fn configCalibration() -> CalibrationConfig {
    CalibrationConfig {
        backoff: Duration::ZERO,
        ..CalibrationConfig::default()
    }
}
fn backendCalibration() -> MockBackendCalibration {
    MockBackendCalibration::new(vec![(bt("1", "16"), 0.01, 200), (bt("8", "16"), 0.01, 100),])
}
#[test]
fn sequence_lengths_cases() {
    assert_eq!(sequence_lengths(512, 16, 4), vec![16, 64, 256, 512]);
    assert_eq!(sequence_lengths(256, 16, 4), vec![16, 64, 256]);
    assert_eq!(sequence_lengths(8, 16, 4), vec![8]);
}
#[test]
fn value_order_numeric_before_text() {
    let set: std::collections::BTreeSet<ValueCapability> = ["10", "9", "abc", "2", "B"]
        .iter()
        .map(|s| ValueCapability::new(s))
        .collect();
    let sorted: Vec<String> = sort_values(&set)
        .iter()
        .map(|v| v.as_str().to_string())
        .collect();
    assert_eq!(sorted, vec!["2", "9", "10", "B", "abc"]);
}
#[test]
fn rejects_invalid_inputs() {
    let b = backendCalibration();
    let empty = CapabilitySet::new();
    assert_eq!(
        run_calibration(target(), & empty, & modelCalibration(), & b, & configCalibration()).unwrap_err(),
        CalibrationError::Capability
    );
    let mut t = target();
    t.model_id = "other".into();
    assert_eq!(
        run_calibration(t, & capsCalibration(), & modelCalibration(), & b, & configCalibration()).unwrap_err(),
        CalibrationError::TargetMismatch
    );
    let mut m = modelCalibration();
    m.max_seq_len = 0;
    assert!(
        matches!(run_calibration(target(), & capsCalibration(), & m, & b, & configCalibration()).unwrap_err(),
        CalibrationError::Model(_))
    );
}
#[test]
fn normal_mode_selects_faster_candidate() {
    let r = run_calibration(target(), &capsCalibration(), &modelCalibration(), &backendCalibration(), &configCalibration()).unwrap();
    assert_eq!(r.product_size, 2);
    assert_eq!(r.summary.candidate_count, 1);
    assert_eq!(r.summary.front.len(), 1);
    assert_eq!(r.summary.front[0].combination, bt("8", "16"));
    assert_eq!(r.entries.iter().filter(| e | e.stage == StageCalibration::Axis).count(), 2);
    assert_eq!(r.counters.measured, 3);
    assert_eq!(r.counters.stable, 3);
    assert!(! r.budget.exhausted);
}
#[test]
fn full_mode_measures_whole_product() {
    let cfg = CalibrationConfig {
        full_product: true,
        ..configCalibration()
    };
    let r = run_calibration(target(), &capsCalibration(), &modelCalibration(), &backendCalibration(), &cfg).unwrap();
    assert!(r.entries.iter().all(| e | e.stage == StageCalibration::Full));
    assert_eq!(r.summary.candidate_count, 2);
    assert_eq!(r.summary.front.len(), 1);
    assert_eq!(r.summary.front[0].combination, bt("8", "16"));
}
#[test]
fn deviation_above_max_is_discarded() {
    let b = MockBackendCalibration::new(
        vec![(bt("1", "16"), 0.5, 200), (bt("8", "16"), 0.01, 100)],
    );
    let cfg = CalibrationConfig {
        full_product: true,
        ..configCalibration()
    };
    let r = run_calibration(target(), &capsCalibration(), &modelCalibration(), &b, &cfg).unwrap();
    assert_eq!(r.entries[0].outcome, Outcome::Discarded(DiscardReason::ExceedsMax));
    assert_eq!(r.counters.discarded, 1);
    assert_eq!(r.summary.front.len(), 1);
}
#[test]
fn fatal_aborts_run() {
    let mut b = backendCalibration();
    b.fatal_on = Some(bt("8", "16"));
    let err = run_calibration(target(), &capsCalibration(), &modelCalibration(), &b, &configCalibration()).unwrap_err();
    assert_eq!(err, CalibrationError::Backend("boom".into()));
}
#[test]
fn zero_budget_skips_everything() {
    let cfg = CalibrationConfig {
        total_budget: Some(Duration::ZERO),
        ..configCalibration()
    };
    let r = run_calibration(target(), &capsCalibration(), &modelCalibration(), &backendCalibration(), &cfg).unwrap();
    assert!(r.budget.exhausted);
    assert!(r.summary.front.is_empty());
    assert!(
        r.entries.iter().all(| e | e.outcome == Outcome::Skipped(SkipReason::Budget))
    );
}
#[test]
fn unavailable_device_is_skipped() {
    let mut b = backendCalibration();
    b.unavailable_time = true;
    let cfg = CalibrationConfig {
        full_product: true,
        ..configCalibration()
    };
    let r = run_calibration(target(), &capsCalibration(), &modelCalibration(), &b, &cfg).unwrap();
    assert!(
        r.entries.iter().all(| e | e.outcome ==
        Outcome::Skipped(SkipReason::DeviceUnavailable))
    );
}
#[test]
fn core_axes_multiply_groups() {
    let c = capsCalibration().with(axes::operands(), "fp32").with(axes::operands(), "fp16");
    let b = MockBackendCalibration::new(vec![]);
    let r = run_calibration(target(), &c, &modelCalibration(), &b, &configCalibration()).unwrap();
    assert_eq!(r.product_size, 4);
    let axis_entries = r.entries.iter().filter(|e| e.stage == StageCalibration::Axis).count();
    assert_eq!(axis_entries, 4);
    let _ = comboCalibration(&[]);
}
